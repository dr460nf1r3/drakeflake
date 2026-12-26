mod rows;

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use drakeflake_devshell::{Template, lines_to_paste};
use qtbridge::qobject;
use rows::{folder_rows, new_shell, outcome, shell_row, templates};
use serde_json::{Value, json};

use super::config::SavedConfig;
use super::file_changes::change_rows;
use crate::hub::devshells::{
    self, Contents, DevShellsMsg, Folder, PackageChange, ShellPlan, Shells,
};
use crate::hub::{Hub, HubError, Outcome, Request, Ticket};
use crate::models::vec_model::handle_all;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
enum Stage {
    #[default]
    Idle,
    Writing,
    Checking,
    Ready,
    Broken(String),
    NotWritten,
    Undone,
}

/// The development shells of one project folder at a time.
#[derive(Default)]
pub struct DevShellsModel {
    hub: Arc<Hub>,
    config: Rc<SavedConfig>,
    /// The folder of the loaded flake.
    loaded: Option<PathBuf>,
    chosen: Option<(PathBuf, Folder)>,
    has_direnv: bool,
    /// `None` before the first read of the chosen folder.
    shells: Option<Shells>,
    reading: Request,
    planning: Request,
    plan: Option<ShellPlan>,
    stage: Stage,
    /// The last change, for its undo.
    written: Option<ShellPlan>,
    direnv_error: String,
}

impl DevShellsModel {
    pub fn new(hub: Arc<Hub>, config: Rc<SavedConfig>) -> Self {
        Self {
            hub,
            config,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: DevShellsMsg) {
        match message {
            DevShellsMsg::Reset => self.on_other_flake(),
            DevShellsMsg::Read(reply) => {
                if let Some(shells) = self.reading.answer(reply) {
                    self.shells = Some(shells);
                }
            }
            DevShellsMsg::Planned(reply) => {
                if let Some(plan) = self.planning.answer(reply) {
                    self.plan = Some(*plan);
                }
            }
            DevShellsMsg::Written(outcome) => self.on_written(outcome),
            DevShellsMsg::Checked(checked) => {
                self.stage = checked.map_or_else(Stage::Broken, |()| Stage::Ready);
            }
            DevShellsMsg::NotAllowed(error) => self.direnv_error = error,
        }
    }

    fn on_other_flake(&mut self) {
        self.stop_planning();
        self.loaded = devshells::loaded_folder(&self.hub);

        let is_remembered = self
            .folder()
            .is_some_and(|folder| self.config.read(|config| config.projects.has(&folder)));

        if !is_remembered {
            self.select(None);
        }
    }

    fn on_written(&mut self, outcome: Outcome) {
        let is_undo = self
            .written
            .as_ref()
            .is_none_or(|plan| plan.shell.is_none());

        self.stage = match (outcome, is_undo) {
            (Outcome::Succeeded, false) => Stage::Checking,
            (Outcome::Succeeded, true) => Stage::Undone,
            (Outcome::Failed | Outcome::Cancelled, _) => Stage::NotWritten,
        };

        if self.stage != Stage::Checking {
            self.written = None;
        }

        self.look_again();
    }

    /// The folder can hold other files since the last look.
    fn look_again(&mut self) {
        if let Some((dir, _)) = self.chosen.take() {
            self.look(dir);
        }
    }

    fn look(&mut self, dir: PathBuf) {
        let folder = Folder::at(&dir);
        let has_flake = folder.contents == Contents::Flake;

        // Nix copies a folder without git to the store as a whole, so the user is asked first.
        let is_free =
            folder.repository || self.shells.is_some() || self.loaded.as_ref() == Some(&dir);

        self.chosen = Some((dir, folder));

        if has_flake && is_free {
            self.ask_for_shells();
        } else {
            self.shells = None;
        }
    }

    fn ask_for_shells(&mut self) {
        if let Some((dir, _)) = &self.chosen {
            self.reading
                .ask((), devshells::read(&self.hub, dir.clone()));
        }
    }

    fn select(&mut self, dir: Option<PathBuf>) {
        self.reading.reset();
        self.stop_planning();
        self.shells = None;
        self.chosen = None;
        self.clear_outcome();

        if let Some(dir) = dir {
            self.look(dir);
        }
    }

    fn folder(&self) -> Option<String> {
        let (dir, _) = self.chosen.as_ref()?;
        Some(dir.to_string_lossy().into_owned())
    }

    fn stop_planning(&mut self) {
        self.planning.reset();
        self.plan = None;
    }

    fn plan_with(&mut self, ask: impl FnOnce(&Arc<Hub>, PathBuf) -> Option<Ticket>) {
        self.stop_planning();
        self.clear_outcome();

        if let Some(ticket) = self
            .chosen
            .as_ref()
            .and_then(|(dir, _)| ask(&self.hub, dir.clone()))
        {
            self.planning.ask((), ticket);
        }

        self.state_changed();
    }

    /// A change that still runs keeps its place.
    fn clear_outcome(&mut self) {
        if !matches!(self.stage, Stage::Writing | Stage::Checking) {
            self.stage = Stage::Idle;
            self.written = None;
            self.direnv_error.clear();
        }
    }

    fn write(&mut self, plan: ShellPlan) -> Result<(), HubError> {
        devshells::write(&self.hub, plan.clone())?;
        self.written = Some(plan);
        self.stage = Stage::Writing;
        self.direnv_error.clear();
        Ok(())
    }

    /// A flake that has shells already keeps the names they have.
    fn free_name(&self, template: Template) -> &'static str {
        let is_taken = self.shells.as_ref().is_some_and(|found| {
            found
                .shells
                .iter()
                .any(|shell| shell.name == Template::SHELL)
        });

        match (is_taken, template) {
            (false, _) => Template::SHELL,
            (true, Template::Empty) => "shell",
            (true, template) => template.as_str(),
        }
    }
}

#[qobject]
impl DevShellsModel {
    qproperty!("view", Read = view, Notify = state_changed);

    pub fn view(&self) -> Value {
        let facts = self.chosen.as_ref().map(|(_, facts)| facts);
        let shells = self.shells.as_ref();

        json!({
            "folders": self.config.read(|config| folder_rows(self.loaded.as_deref(), &config.projects.folders)),
            "folder": self.folder().unwrap_or_default(),
            "contents": facts.map_or("", |facts| facts.contents.as_str()),
            "repository": facts.is_some_and(|facts| facts.repository),
            "envrc": facts.and_then(|facts| facts.envrc.as_deref()),
            "direnv": self.has_direnv,
            "templates": templates(),
            "reading": self.reading.is_running(),
            "read": shells.is_some(),
            "error": self.reading.error(),
            "shells": shells.map_or_else(Vec::new, |found| found.shells.iter().map(shell_row).collect()),
            "otherPlatforms": shells.map_or(0, |found| found.other_platforms),
            "planning": self.planning.is_running(),
            "plan": self.plan.as_ref().map_or_else(|| json!([]), |plan| change_rows(plan.changes.files())),
            "creates": self.plan.as_ref().is_some_and(|plan| plan.repository),
            "allows": self.plan.as_ref().is_some_and(|plan| plan.allow),
            "planError": self.planning.error(),
            "outcome": outcome(&self.stage, &self.direnv_error),
        })
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().dev_shells.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    /// Shows the loaded flake first. Another folder is only read when the user picks it.
    #[qslot]
    pub fn load(&mut self) {
        // While the flake is read again there is no target.
        self.loaded = devshells::loaded_folder(&self.hub).or_else(|| self.loaded.take());
        self.has_direnv = devshells::has_direnv();

        if self.chosen.is_some() {
            self.look_again();
        } else {
            self.select(self.loaded.clone());
        }

        self.state_changed();
    }

    #[qslot]
    pub fn choose(&mut self, folder: String) {
        self.select(Some(folder.into()));
        self.state_changed();
    }

    /// Remembers the folder. Returns the reason of a refusal.
    #[qslot]
    pub fn add(&mut self, folder: String) -> String {
        let dir = match devshells::chosen_folder(&folder) {
            Ok(dir) => dir,
            Err(error) => return error.to_string(),
        };

        if self.loaded.as_ref() != Some(&dir) {
            self.config.update(|config| {
                config.projects.add(&dir.to_string_lossy());
            });
        }

        self.select(Some(dir));
        self.state_changed();
        String::new()
    }

    /// Nothing in the folder changes.
    #[qslot]
    pub fn forget(&mut self, folder: String) {
        self.config.update(|config| config.projects.remove(&folder));

        if self.folder().is_some_and(|chosen| chosen == folder) {
            self.select(self.loaded.clone());
        }

        self.state_changed();
    }

    /// Evaluates the code of the project.
    #[qslot]
    pub fn read(&mut self) {
        self.ask_for_shells();
        self.state_changed();
    }

    /// Returns why no terminal opened.
    #[qslot]
    pub fn open_shell(&self, name: String) -> String {
        self.chosen
            .as_ref()
            .and_then(|(dir, _)| devshells::open(dir, &name).err())
            .map_or_else(String::new, |error| error.to_string())
    }

    /// `choice` holds `template`, `packages`, `repository` and `allow`.
    #[qslot]
    pub fn plan_new(&mut self, choice: Value) {
        self.plan_with(|hub, dir| Some(devshells::plan_new(hub, new_shell(dir, &choice)?)));
    }

    #[qslot]
    pub fn plan_package(&mut self, shell: String, attr: String, add: bool) {
        let change = if add {
            PackageChange::Add(attr.into())
        } else {
            PackageChange::Remove(attr.into())
        };

        self.plan_with(|hub, dir| Some(devshells::plan_packages(hub, dir, shell, change)));
    }

    /// The shell for a `flake.nix` that exists, which the app does not write.
    #[qslot]
    pub fn lines(&self, template: String, packages: Vec<String>) -> String {
        let packages: Vec<_> = packages.into_iter().map(Into::into).collect();

        Template::from_name(&template)
            .and_then(|template| Some((template, template.packages(&packages).ok()?)))
            .map_or_else(String::new, |(template, packages)| {
                lines_to_paste(
                    self.free_name(template),
                    &drakeflake_flake::platform(),
                    &packages,
                )
            })
    }

    #[qslot]
    pub fn apply_plan(&mut self) {
        if let Some(plan) = self.plan.take() {
            self.planning.clear_error();

            if let Err(error) = self.write(plan.clone()) {
                self.planning.fail((), &error);
                self.plan = Some(plan);
            }
        }

        self.state_changed();
    }

    #[qslot]
    pub fn undo(&mut self) {
        if let Some(plan) = self.written.clone()
            && let Err(error) = self.write(plan.reversed())
        {
            self.planning.fail((), &error);
        }

        self.state_changed();
    }

    #[qslot]
    pub fn drop_plan(&mut self) {
        self.stop_planning();
        self.state_changed();
    }

    #[qslot]
    pub fn dismiss(&mut self) {
        self.planning.clear_error();
        self.clear_outcome();
        self.state_changed();
    }
}

#[cfg(test)]
mod tests;
