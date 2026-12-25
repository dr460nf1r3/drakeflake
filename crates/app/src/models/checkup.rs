mod row;
mod useless;

use std::sync::Arc;

use drakeflake_checkup::{Finding, Fix, Tool};
use drakeflake_exec::CancelToken;
use qtbridge::qobject;
use row::row;
use serde_json::{Value, json};
use useless::UselessSearch;

use crate::hub::changeset::ChangeSet;
use crate::hub::checkup::{Checkup, CheckupMsg};
use crate::hub::{Hub, Outcome, PlanNumber};
use crate::models::file_changes::change_rows;
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct CheckupModel {
    hub: Arc<Hub>,
    checkup: Option<Checkup>,
    running: Option<CancelToken>,
    planning: Option<CancelToken>,
    plan_number: PlanNumber,
    plan: ChangeSet,
    error: String,
    useless: UselessSearch,
}

impl CheckupModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: CheckupMsg) {
        match message {
            CheckupMsg::Reset => {
                self.checkup = None;
                self.running = None;
                self.error.clear();
                self.forget_plan();
                self.useless = UselessSearch::default();
            }
            CheckupMsg::Checked(result) => {
                self.running = None;

                match result {
                    Ok(checkup) => {
                        self.checkup = Some(checkup);
                        self.useless.repeat(&self.hub);
                    }
                    Err(error) if error.is_cancelled() => {}
                    Err(error) => self.error = error.to_string(),
                }
            }
            CheckupMsg::Useless(result) => {
                if let Err(error) = self.useless.found(result, self.checkup.as_mut()) {
                    self.error = error.to_string();
                }
            }
            CheckupMsg::Planned {
                number,
                result: _,
                notes: _,
            } if number != self.plan_number => {
                log::debug!("dropping the fix plan of an older request");
            }
            CheckupMsg::Planned {
                number: _,
                result,
                notes,
            } => {
                self.planning = None;
                self.useless.set_notes(notes);

                match result {
                    Ok(plan) => self.plan = plan,
                    Err(error) => self.error = error.to_string(),
                }
            }
            CheckupMsg::Applied(Outcome::Succeeded) => self.start(),
            CheckupMsg::Applied(Outcome::Failed | Outcome::Cancelled) => {
                "The files were not changed. See the Console for details."
                    .clone_into(&mut self.error);
            }
        }
    }

    fn start(&mut self) {
        if self.running.is_none() {
            self.error.clear();
            self.useless.cancel();
            self.running = Some(self.hub.check_flake());
        }
    }

    fn forget_plan(&mut self) {
        self.plan = ChangeSet::default();
        self.useless.set_notes(Vec::new());

        if let Some(token) = self.planning.take() {
            token.cancel();
        }

        self.plan_number = self.plan_number.next();
    }

    fn findings(&self) -> &[Finding] {
        self.checkup
            .as_ref()
            .map_or(&[], |checkup| checkup.findings.as_slice())
    }
}

#[qobject]
impl CheckupModel {
    qproperty!("checking", Read = checking, Notify = state_changed);
    qproperty!("checked", Read = checked, Notify = state_changed);
    qproperty!("rows", Read = rows, Notify = state_changed);
    qproperty!("missing", Read = missing, Notify = state_changed);
    qproperty!("problems", Read = problems, Notify = state_changed);
    qproperty!("planning", Read = planning, Notify = state_changed);
    qproperty!("plan", Read = plan, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("useless", Read = useless, Notify = state_changed);

    pub const fn checking(&self) -> bool {
        self.running.is_some()
    }

    pub const fn checked(&self) -> bool {
        self.checkup.is_some()
    }

    pub fn rows(&self) -> Value {
        self.checkup
            .iter()
            .flat_map(|checkup| {
                checkup.findings.iter().enumerate().map(|(id, finding)| {
                    let path = checkup.dir.join(&finding.file);
                    row(id, finding, &path.to_string_lossy())
                })
            })
            .collect()
    }

    pub fn missing(&self) -> Value {
        let missing = self.checkup.iter().flat_map(|checkup| &checkup.missing);
        missing.map(|tool: &Tool| json!(tool.name())).collect()
    }

    pub fn problems(&self) -> Value {
        let problems = self.checkup.iter().flat_map(|checkup| &checkup.problems);
        problems.map(|problem| json!(problem)).collect()
    }

    pub const fn planning(&self) -> bool {
        self.planning.is_some()
    }

    pub fn plan(&self) -> Value {
        change_rows(self.plan.files())
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub fn useless(&self) -> Value {
        self.useless.view()
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().checkup.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    /// Checks when there is no result for the selected flake yet.
    #[qslot]
    pub fn load(&mut self) {
        let target = self.hub.target();
        let known = self.checkup.as_ref().map(|checkup| &checkup.target);

        if target.is_some() && known != target.as_ref() {
            self.checkup = None;
            self.start();
            self.state_changed();
        }
    }

    #[qslot]
    pub fn check(&mut self) {
        self.start();
        self.state_changed();
    }

    #[qslot]
    pub fn cancel(&self) {
        if let Some(token) = &self.running {
            token.cancel();
        }
    }

    /// Stops the search when it runs. The settings are added to `rows`.
    #[qslot]
    pub fn search_useless(&mut self) {
        self.error.clear();
        self.useless.toggle(&self.hub);
        self.state_changed();
    }

    /// `ids` are from `rows`. The result arrives in `plan`.
    #[qslot]
    pub fn plan_fixes(&mut self, ids: Vec<String>) {
        let fixes: Vec<(String, Fix)> = ids
            .iter()
            .filter_map(|id| self.findings().get(id.parse::<usize>().ok()?))
            .filter_map(|finding| Some((finding.file.clone(), finding.fix.clone()?)))
            .collect();

        self.error.clear();
        self.forget_plan();
        if !fixes.is_empty() {
            self.planning = Some(self.hub.plan_fixes(self.plan_number, fixes));
        }

        self.state_changed();
    }

    #[qslot]
    pub fn apply_plan(&mut self) {
        let plan = core::mem::take(&mut self.plan);

        if let Err(error) = self.hub.apply_fixes(plan) {
            self.error = error.to_string();
        }

        self.state_changed();
    }

    #[qslot]
    pub fn drop_plan(&mut self) {
        self.forget_plan();
        self.state_changed();
    }

    #[qslot]
    pub fn dismiss_error(&mut self) {
        self.error.clear();
        self.state_changed();
    }
}

#[cfg(test)]
mod tests;
