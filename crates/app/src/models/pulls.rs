mod rows;
mod schedule;

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use drakeflake_exec::CancelToken;
use drakeflake_pulls::{Checked, Closed, GithubError, PullReference, Repo, Sources, Tracked};
use drakeflake_render::PackageAttr;
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::{Hub, PullsError, PullsMsg};
use crate::models::config::SavedConfig;
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct PullsModel {
    hub: Arc<Hub>,
    config: Rc<SavedConfig>,
    loaded: bool,
    sources: Sources,
    pulls: Vec<Tracked>,
    /// Why the page cannot work with this flake.
    error: String,
    /// What went wrong with the last action, for a message the user can close.
    problem: String,
    add_error: String,
    /// When GitHub answers again, in seconds since the epoch. Zero without a limit.
    limited_until: i64,
    checking: bool,
    adding: bool,
    add_token: Option<CancelToken>,
    /// The last check, also when it failed. A changed lock file or system allows the next at once.
    tried: Option<Instant>,
    /// Packages the last asked pull request may change, `None` until the answer is there.
    suggested: Option<(u32, Vec<PackageAttr>)>,
}

impl PullsModel {
    pub fn new(hub: Arc<Hub>, config: Rc<SavedConfig>) -> Self {
        Self {
            hub,
            config,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: PullsMsg) {
        match message {
            PullsMsg::Unavailable(error) => {
                self.loaded = true;
                self.error = error.to_string();
                self.pulls.clear();
                self.sources = Sources::default();
            }
            PullsMsg::Shown {
                sources,
                pulls,
                set_aside,
            } => self.show(sources, pulls, set_aside),
            PullsMsg::Checked(result) => {
                self.checking = false;
                match result {
                    Ok(checked) => self.report(&checked),
                    Err(error) => self.problem = error.to_string(),
                }
            }
            PullsMsg::Added(result) => {
                self.adding = false;
                self.add_token = None;
                match result {
                    Ok(checked) => self.report(&checked),
                    Err(error) if error.is_cancelled() => {}
                    Err(error) => self.refuse(&error),
                }
            }
            PullsMsg::Suggested(number, names) => self.suggested = Some((number, names)),
            PullsMsg::EditFailed(error) => self.problem = error.to_string(),
        }
    }

    fn show(&mut self, sources: Sources, pulls: Vec<Tracked>, set_aside: Option<PathBuf>) {
        self.loaded = true;
        self.error.clear();

        if self.sources != sources {
            self.sources = sources;
            self.tried = None;
        }

        self.pulls = pulls;

        if let Some(path) = set_aside {
            self.problem = format!(
                "The list of pull requests could not be read. It was moved to {}.",
                path.display()
            );
        }
    }

    fn report(&mut self, checked: &Checked) {
        self.limited_until = 0;
        self.problem = checked
            .failed
            .iter()
            .map(|(repo, number, error)| format!("{repo}#{number}: {error}"))
            .chain(checked.stopped.as_ref().map(ToString::to_string))
            .chain(checked.login_problem.clone())
            .collect::<Vec<_>>()
            .join("\n");

        if let Some(error) = &checked.stopped {
            self.note_limit(error);
        }
    }

    fn refuse(&mut self, error: &PullsError) {
        self.add_error = error.to_string();

        if let PullsError::Github(error) = error {
            self.note_limit(error);
        }
    }

    const fn note_limit(&mut self, error: &GithubError) {
        if let GithubError::LimitReached(Some(until)) = error {
            self.limited_until = *until;
        }
    }
}

#[qobject]
impl PullsModel {
    qproperty!("loaded", Read = loaded, Notify = state_changed);
    qproperty!("pulls", Read = pulls, Notify = state_changed);
    qproperty!("inputs", Read = inputs, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("problem", Read = problem, Notify = state_changed);
    qproperty!("add_error", Read = add_error, Notify = state_changed);
    qproperty!(
        "limited_until",
        Read = limited_until,
        Notify = state_changed
    );
    qproperty!("settings", Read = settings, Notify = state_changed);
    qproperty!(
        "waiting_count",
        Read = waiting_count,
        Notify = state_changed
    );
    qproperty!("suggested", Read = suggested, Notify = state_changed);
    qproperty!("checking", Read = checking, Notify = state_changed);
    qproperty!("adding", Read = adding, Notify = state_changed);

    pub const fn loaded(&self) -> bool {
        self.loaded
    }

    pub fn pulls(&self) -> Value {
        rows::pulls(&self.pulls, &self.sources)
    }

    pub fn inputs(&self) -> Value {
        rows::inputs(&self.sources)
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub fn problem(&self) -> String {
        self.problem.clone()
    }

    pub fn add_error(&self) -> String {
        self.add_error.clone()
    }

    pub const fn limited_until(&self) -> i64 {
        self.limited_until
    }

    pub fn settings(&self) -> Value {
        json!(self.settings_now())
    }

    pub fn waiting_count(&self) -> i32 {
        let waiting = self
            .pulls
            .iter()
            .filter(|pull| {
                self.sources
                    .facts(pull)
                    .is_some_and(|facts| pull.waits_for_update(facts))
            })
            .count();

        i32::try_from(waiting).unwrap_or(i32::MAX)
    }

    pub fn suggested(&self) -> Value {
        self.suggested.as_ref().map_or(
            Value::Null,
            |(number, names)| json!({"number": number, "names": names}),
        )
    }

    pub const fn checking(&self) -> bool {
        self.checking
    }

    pub const fn adding(&self) -> bool {
        self.adding
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().pulls.take();

        if handle_all(self, messages, Self::handle) {
            // A changed lock file is checked right away.
            self.start_if_due();
            self.state_changed();
        }
    }

    #[qslot]
    pub fn load(&self) {
        self.hub.load_pulls();
    }

    #[qslot]
    pub fn check(&mut self) {
        if self.checking {
            return;
        }

        log::info!("checking {} pull requests", self.pulls.len());
        self.start_check(Closed::Ask);
        self.state_changed();
    }

    #[qslot]
    pub fn check_if_due(&mut self) {
        if self.start_if_due() {
            self.state_changed();
        }
    }

    #[qslot]
    pub fn set_check(&mut self, name: String) -> String {
        let refusal = schedule::refusal(self.store_check(&name));
        self.state_changed();
        refusal
    }

    #[qslot]
    pub fn set_github_login(&mut self, enabled: bool) {
        log::info!("GitHub CLI login for pull requests: {enabled}");
        self.config
            .update(|config| config.pull_requests.github_login = enabled);
        self.state_changed();
    }

    #[qslot]
    pub fn set_check_minutes(&mut self, minutes: i32) -> String {
        let refusal = schedule::refusal(self.store_minutes(minutes));
        self.state_changed();
        refusal
    }

    /// The inputs that lock the repository of `text`, for the choice between several.
    #[qslot]
    pub fn inputs_for(&self, text: String) -> Value {
        let repo = match text.parse() {
            Ok(PullReference::Number(_)) => Repo::nixpkgs(),
            Ok(PullReference::Address(repo, _)) => repo,
            Err(_) => return json!([]),
        };

        json!(self.sources.of_repo(&repo))
    }

    #[qslot]
    pub fn add(&mut self, text: String, input: String) {
        self.add_error.clear();

        match text.parse::<PullReference>() {
            Ok(reference) => {
                self.adding = true;
                self.add_token = Some(self.hub.add_pull(reference, input, self.login_use()));
            }
            Err(error) => self.add_error = error.to_string(),
        }

        self.state_changed();
    }

    /// `adding` stays until the job has ended, so no second one overlaps it.
    #[qslot]
    pub fn cancel_add(&self) {
        if let Some(token) = &self.add_token {
            token.cancel();
        }
    }

    #[qslot]
    pub fn forget_add_error(&mut self) {
        self.add_error.clear();
        self.state_changed();
    }

    #[qslot]
    pub fn remove(&self, repo: String, number: i32) {
        if let (Ok(repo), Ok(number)) = (repo.parse(), u32::try_from(number)) {
            self.hub.remove_pull(repo, number);
        }
    }

    /// Asks which packages a tracked pull request of nixpkgs changes.
    #[qslot]
    pub fn suggest_packages(&mut self, number: i32) {
        self.suggested = None;

        let tracked = self.pulls.iter().find(|pull| {
            u32::try_from(number).is_ok_and(|number| pull.is(&Repo::nixpkgs(), number))
        });

        if let Some(pull) = tracked {
            self.hub
                .suggest_packages(pull.number, pull.title.clone(), self.login_use());
        }

        self.state_changed();
    }

    #[qslot]
    pub fn clear_done(&self) {
        self.hub.clear_done_pulls();
    }

    #[qslot]
    pub fn dismiss_problem(&mut self) {
        self.problem.clear();
        self.state_changed();
    }
}

#[cfg(test)]
mod tests;
