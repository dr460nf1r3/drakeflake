mod row;
mod useless;

use std::sync::Arc;

use drakeflake_checkup::{Finding, Fix, Tool};
use qtbridge::qobject;
use row::row;
use serde_json::{Value, json};
use useless::UselessSearch;

use crate::hub::checkup::{Checkup, CheckupFailure, CheckupMsg, FixPlan};
use crate::hub::{Hub, Outcome, Reply, Request, Unanswered, checkup};
use crate::models::file_changes::change_rows;
use crate::models::vec_model::hub_model;

#[derive(Default)]
pub struct CheckupModel {
    hub: Arc<Hub>,
    checkup: Option<Checkup>,
    checking: Request,
    /// A reload stopped the check, so it starts again when the files are read.
    interrupted: bool,
    planning: Request,
    plan: FixPlan,
    useless: UselessSearch,
}

hub_model!(CheckupModel);
hub_model!(CheckupModel, checkup, state_changed);

impl CheckupModel {
    fn handle(&mut self, message: CheckupMsg) {
        match message {
            CheckupMsg::Reset => {
                *self = Self {
                    hub: Arc::clone(&self.hub),
                    ..Self::default()
                }
            }
            CheckupMsg::Reloaded if self.interrupted => self.start(),
            CheckupMsg::Activated if self.misses_a_tool() => self.start(),
            CheckupMsg::Reloaded | CheckupMsg::Activated => {}
            CheckupMsg::Checked(reply) => self.checked_now(reply),
            CheckupMsg::Useless(reply) => self.useless.found(reply, self.checkup.as_mut()),
            CheckupMsg::Planned(reply) => {
                if let Some(plan) = self.planning.answer(reply) {
                    self.plan = plan;
                }
            }
            CheckupMsg::Applied(Outcome::Succeeded) => self.start(),
            CheckupMsg::Applied(Outcome::Failed | Outcome::Cancelled) => self.planning.fail(
                (),
                &"The files were not changed. See the Console for details.",
            ),
        }
    }

    fn checked_now(&mut self, reply: Reply<Checkup, CheckupFailure>) {
        match self.checking.settle(reply) {
            Some(((), Ok(checkup))) => {
                self.checkup = Some(checkup);
                self.useless.repeat(&self.hub);
            }
            Some(((), Err(Unanswered::Stopped | Unanswered::NoTarget))) => self.interrupted = true,
            Some(((), Err(error))) => self.checking.fail((), &error),
            None => {}
        }
    }

    fn misses_a_tool(&self) -> bool {
        self.checkup
            .as_ref()
            .is_some_and(|checkup| !checkup.missing.is_empty())
    }

    fn start(&mut self) {
        if !self.checking.is_running() {
            self.interrupted = false;
            self.clear_errors();
            self.useless.cancel();
            self.checking.ask((), checkup::check(&self.hub));
        }
    }

    fn clear_errors(&mut self) {
        self.checking.clear_error();
        self.useless.clear_error();
        self.planning.clear_error();
    }

    fn forget_plan(&mut self) {
        self.plan = FixPlan::default();
        self.planning.reset();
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
        self.checking.is_running() || self.interrupted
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
        self.planning.is_running()
    }

    pub fn plan(&self) -> Value {
        change_rows(self.plan.changes.files())
    }

    pub fn error(&self) -> String {
        [
            self.checking.error(),
            self.useless.error(),
            self.planning.error(),
        ]
        .into_iter()
        .find(|error| !error.is_empty())
        .unwrap_or_default()
    }

    pub fn useless(&self) -> Value {
        self.useless.view(&self.plan.notes)
    }

    #[qsignal]
    fn state_changed(&mut self);

    /// Checks when there is no result for the selected flake yet.
    #[qslot]
    pub fn load(&mut self) {
        if self.checkup.is_none() && self.hub.target().is_some() {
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
    pub fn cancel(&mut self) {
        self.checking.cancel();
    }

    /// Stops the search when it runs. The settings are added to `rows`.
    #[qslot]
    pub fn search_useless(&mut self) {
        self.clear_errors();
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

        self.clear_errors();
        self.forget_plan();

        if !fixes.is_empty() {
            self.planning.ask((), checkup::plan(&self.hub, fixes));
        }

        self.state_changed();
    }

    #[qslot]
    pub fn apply_plan(&mut self) {
        let plan = core::mem::take(&mut self.plan.changes);

        if let Err(error) = checkup::apply(&self.hub, plan) {
            self.planning.fail((), &error);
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
        self.clear_errors();
        self.state_changed();
    }
}

#[cfg(test)]
mod tests;
