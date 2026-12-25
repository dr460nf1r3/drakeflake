mod own;

use std::sync::Arc;

use drakeflake_checkup::{Finding, Fix, Kind, Tool};
use drakeflake_exec::CancelToken;
use own::OwnFiles;
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::checkup::{Checkup, CheckupMsg, FileChange};
use crate::hub::{Hub, Outcome, PlanNumber};
use crate::models::vec_model::handle_all;

/// A dialog cannot show more in a useful way.
const DIFF_LINES: usize = 400;

#[derive(Default)]
pub struct CheckupModel {
    hub: Arc<Hub>,
    checkup: Option<Checkup>,
    running: Option<CancelToken>,
    planning: bool,
    plan_number: PlanNumber,
    plan: Vec<FileChange>,
    error: String,
    own: OwnFiles,
}

impl CheckupModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            own: OwnFiles::new(Arc::clone(&hub)),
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
                self.own.reset();
            }
            CheckupMsg::Own(own) => self.own.handle(own),
            CheckupMsg::Checked(result) => {
                self.running = None;

                match result {
                    Ok(checkup) => self.checkup = Some(checkup),
                    Err(error) if error.is_cancelled() => {}
                    Err(error) => self.error = error.to_string(),
                }
            }
            CheckupMsg::Planned { number, result: _ } if number != self.plan_number => {
                log::debug!("dropping the fix plan of an older request");
            }
            CheckupMsg::Planned { number: _, result } => {
                self.planning = false;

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
            self.running = Some(self.hub.check_flake());
        }
    }

    fn forget_plan(&mut self) {
        self.plan.clear();
        self.planning = false;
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
    qproperty!("own_files", Read = own_files, Notify = state_changed);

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
        self.planning
    }

    pub fn plan(&self) -> Value {
        change_rows(&self.plan)
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub fn own_files(&self) -> Value {
        self.own.view()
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
        self.planning = !fixes.is_empty();

        if self.planning {
            self.hub.plan_fixes(self.plan_number, fixes);
        }

        self.state_changed();
    }

    #[qslot]
    pub fn apply_plan(&mut self) {
        let changes = core::mem::take(&mut self.plan);

        if let Err(error) = self.hub.apply_fixes(changes) {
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

    #[qslot]
    pub fn look_at(&self, option: String, type_name: String, files: Vec<String>) {
        self.own.look_at(option, type_name, files);
    }

    #[qslot]
    pub fn list_targets(&mut self, option: String) {
        self.own.list_targets(option);
        self.state_changed();
    }

    #[qslot]
    pub fn plan_change(&mut self, option: String, type_name: String, file: String, input: String) {
        self.own.plan_change(option, type_name, file, input);
        self.state_changed();
    }

    #[qslot]
    pub fn plan_move(&mut self, option: String, file: String) {
        self.own.plan_move(option, file);
        self.state_changed();
    }

    #[qslot]
    pub fn plan_renames(&mut self, renamings: Value) {
        self.own.plan_renames(&renamings);
        self.state_changed();
    }

    #[qslot]
    pub fn apply_own(&mut self) {
        self.own.apply_plan();
        self.state_changed();
    }

    #[qslot]
    pub fn undo_own(&mut self) {
        self.own.undo();
        self.state_changed();
    }

    #[qslot]
    pub fn drop_own(&mut self) {
        self.own.stop_planning();
        self.state_changed();
    }

    #[qslot]
    pub fn dismiss_own(&mut self) {
        self.own.dismiss();
        self.state_changed();
    }
}

pub fn change_row(change: &FileChange) -> Value {
    let lines: Vec<&str> = change.diff.lines().take(DIFF_LINES).collect();

    json!({
        "file": change.file,
        "diff": lines.join("\n"),
        "more": change.diff.lines().count() - lines.len(),
    })
}

pub fn change_rows(changes: &[FileChange]) -> Value {
    changes.iter().map(change_row).collect()
}

fn row(id: usize, finding: &Finding, path: &str) -> Value {
    let (kind, other) = match &finding.kind {
        Kind::UnusedInput => ("unused", Value::Null),
        Kind::SecondCopy => ("copy", Value::Null),
        Kind::RepeatedPackage { file, line } => ("package", json!({ "file": file, "line": line })),
        Kind::DeadCode => ("dead", Value::Null),
        Kind::Lint => ("lint", Value::Null),
    };

    let target = match &finding.fix {
        Some(Fix::Follow {
            target,
            parent: _,
            child: _,
        }) => target.as_str(),
        Some(Fix::RemoveInput(_) | Fix::DeadCode | Fix::Replace(_)) | None => "",
    };

    json!({
        // QML would turn a number into a float.
        "id": id.to_string(),
        "kind": kind,
        "other": other,
        "file": finding.file,
        "path": path,
        "line": finding.site.line,
        "text": finding.text,
        "target": target,
        "fixable": finding.fix.is_some(),
    })
}

#[cfg(test)]
mod tests;
