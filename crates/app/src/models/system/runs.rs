use core::fmt;
use std::path::PathBuf;

use drakeflake_state::ManagedState;
use serde::Deserialize as _;
use serde_json::Value;

use super::SystemModel;
use crate::hub::generations::GenerationAction;
use crate::hub::{
    Capabilities, HubError, Mode, Operation, Outcome, Stop, apply, generations, lock, rebuild,
    review,
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum LastResult {
    #[default]
    Unknown,
    Ok,
    Failed,
    Cancelled,
}

impl fmt::Display for LastResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unknown => "",
            Self::Ok => "ok",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        })
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RunState {
    running: bool,
    operation: Option<Operation>,
    lock_updated: bool,
    last_result: LastResult,
    last_backup: Option<PathBuf>,
    last_commit: Option<String>,
    guard_until: Option<i64>,
    asks_password: bool,
    mode: Option<Mode>,
    stop: Option<Stop>,
    apply_stop: Option<Stop>,
}

impl RunState {
    pub const fn running(&self) -> bool {
        self.running
    }

    pub const fn last_result(&self) -> LastResult {
        self.last_result
    }

    pub fn last_commit(&self) -> Option<&str> {
        self.last_commit.as_deref()
    }

    #[cfg(test)]
    pub fn last_backup(&self) -> Option<&std::path::Path> {
        self.last_backup.as_deref()
    }

    /// Until when the safety timer waits for an answer.
    pub const fn guard_until(&self) -> Option<i64> {
        self.guard_until
    }

    pub const fn wait_for_answer(&mut self, until: i64) {
        self.guard_until = Some(until);
    }

    pub const fn answered(&mut self) {
        self.guard_until = None;
    }

    pub const fn asks_password(&self) -> bool {
        self.asks_password
    }

    pub const fn ask_password(&mut self, asks: bool) {
        self.asks_password = asks;
    }

    pub const fn mark_running(&mut self, operation: Operation) {
        self.running = true;
        self.operation = Some(operation);
        self.stop = None;
        self.lock_updated = false;

        if applies(operation) {
            self.apply_stop = None;
        }
    }

    pub fn operation(&self) -> &'static str {
        self.operation.map_or("", Operation::name)
    }

    pub const fn lock_was_updated(&mut self) {
        self.lock_updated = true;
    }

    /// Until the next run, which may be the rebuild that uses the new versions.
    pub fn lock_updated(&self) -> bool {
        !self.running && self.last_result == LastResult::Ok && self.lock_updated
    }

    /// What the last run was asked to do with the system. Empty for a run that builds none.
    pub fn mode(&self) -> &'static str {
        self.mode.map_or("", Mode::verb)
    }

    /// Why the last run ended without a failure and without a result.
    pub fn stop(&self) -> &'static str {
        self.stop.map_or("", Stop::as_str)
    }

    /// The same for the last run that applied what is saved. Other runs do not change it.
    pub fn apply_stop(&self) -> &'static str {
        self.apply_stop.map_or("", Stop::as_str)
    }

    pub fn stopped(&mut self, stop: Stop) {
        self.stop = Some(stop);

        if self.operation.is_some_and(applies) {
            self.apply_stop = Some(stop);
        }
    }

    pub fn start(&mut self, mode: Option<Mode>) {
        self.mode = mode;
        self.lock_updated = false;
        self.last_result = LastResult::Unknown;
        self.last_commit = None;
        self.running = true;
    }

    /// The result of an earlier run would stand above the reason in the Console.
    pub const fn refused(&mut self) {
        if !self.running {
            self.last_result = LastResult::Failed;
        }
    }

    pub fn forget(&mut self) {
        self.last_backup = None;
        self.last_result = LastResult::Unknown;
    }

    pub const fn can_restore(&self) -> bool {
        !self.running
            && matches!(self.last_result, LastResult::Failed | LastResult::Cancelled)
            && self.last_backup.is_some()
    }

    pub fn finished(&mut self, outcome: Outcome, backup: Option<PathBuf>, commit: Option<String>) {
        self.running = false;
        self.operation = None;
        self.guard_until = None;
        self.asks_password = false;
        self.last_commit = commit;
        self.last_result = match outcome {
            Outcome::Succeeded => LastResult::Ok,
            Outcome::Failed => LastResult::Failed,
            Outcome::Cancelled => LastResult::Cancelled,
        };

        match &backup {
            Some(file) => log::info!(
                "run finished: {}, backup {}",
                self.last_result,
                file.display()
            ),
            None => log::info!("run finished: {}", self.last_result),
        }

        self.last_backup = if outcome.is_success() {
            None
        } else {
            backup.or_else(|| self.last_backup.take())
        };

        crate::macos::window::dock_bounce();
    }
}

impl SystemModel {
    pub(super) fn run_started(&mut self, result: Result<(), HubError>) {
        self.run_started_in(None, result);
    }

    fn run_started_in(&mut self, mode: Option<Mode>, result: Result<(), HubError>) {
        match result {
            Ok(()) => self.run.start(mode),
            Err(error) => {
                self.hub.log_error(error.to_string());
                self.run.refused();
            }
        }
    }

    pub(super) fn started(&mut self, result: Result<(), HubError>) -> String {
        self.started_in(None, result)
    }

    fn started_in(&mut self, mode: Option<Mode>, result: Result<(), HubError>) -> String {
        let error = match result {
            Ok(()) => {
                self.run.start(mode);
                String::new()
            }
            Err(error) => {
                log::error!("cannot start: {error}");
                error.to_string()
            }
        };

        self.state_changed();
        error
    }

    /// The plan comes from the hub, where the changes model keeps the staged edits.
    pub(super) fn parse_apply(
        &self,
        mode: &str,
        allowed: fn(Capabilities) -> &'static [Mode],
    ) -> Option<(ManagedState, Mode)> {
        let Some(parsed) = parse_mode(mode, allowed(self.target.capabilities())) else {
            self.hub.log_error(format!(
                "Apply mode \"{mode}\" is not available for this host here"
            ));
            return None;
        };

        let plan = ManagedState::clone(&self.hub.staged_plan());
        log::info!(
            "{mode} requested: {} options, {} packages in the plan",
            plan.options.len(),
            plan.packages.len()
        );
        Some((plan, parsed))
    }
}

impl SystemModel {
    pub(super) fn start_apply(&mut self, mode: &str) {
        if let Some((plan, mode)) = self.parse_apply(mode, |can| can.apply) {
            let result = apply::start(&self.hub, plan, mode);
            self.run_started_in(Some(mode), result);
        }

        self.state_changed();
    }

    pub(super) fn start_review(&mut self, mode: &str) {
        if let Some((plan, mode)) = self.parse_apply(mode, |can| can.review) {
            let result = review::start(&self.hub, plan, mode);
            self.run_started_in(Some(mode), result);
            self.state_changed();
        }
    }

    pub(super) fn start_restore_history(&mut self, file: String) {
        log::info!("restoring {file}");
        let result = apply::restore(&self.hub, PathBuf::from(file));
        self.run_started(result);
        self.state_changed();
    }

    pub(super) fn start_rebuild(&mut self, mode: &str) -> String {
        let Some(parsed) = parse_mode(mode, self.target.capabilities().rebuild) else {
            log::warn!("ignoring rebuild mode {mode:?}, not available for this host here");
            return format!("Rebuild mode \"{mode}\" is not available for this host here");
        };

        log::info!("rebuild ({mode}) requested");
        let result = rebuild::start(&self.hub, parsed);
        self.started_in(Some(parsed), result)
    }

    pub(super) fn start_lock_update(&mut self, names: &Value) -> String {
        let names = match Vec::<String>::deserialize(names) {
            Ok(names) => names,
            Err(err) => {
                log::warn!("invalid input list from QML: {err}");
                return format!("Invalid input list: {err}");
            }
        };

        log::info!("updating flake inputs {names:?} (empty: all)");
        let result = lock::update(&self.hub, names);
        self.started(result)
    }

    pub(super) fn start_restore_backup(&mut self) {
        let Some(backup) = self.run.last_backup.clone() else {
            log::warn!("restore requested but there is no backup");
            return;
        };

        log::info!("restoring backup {}", backup.display());
        let result = apply::take_back(&self.hub, backup);
        if result.is_ok() {
            self.run.last_backup = None;
        }

        self.run_started(result);
        self.state_changed();
    }

    pub(super) fn start_generation_action(&mut self, id: i32, action: &str) {
        let parsed = action
            .parse::<GenerationAction>()
            .map_err(|error| HubError::invalid(error.to_string()));

        let mode = parsed.as_ref().ok().and_then(GenerationAction::mode);

        let result = parsed
            .and_then(|parsed| {
                let id = u32::try_from(id).map_err(|_out_of_range| {
                    HubError::invalid(format!("Invalid generation {id}"))
                })?;

                generations::act(&self.hub, id, parsed)
            })
            .inspect(|()| log::info!("generation {id}: {action} started"));

        self.run_started_in(mode, result);
        self.state_changed();
    }
}

pub fn parse_mode(text: &str, allowed: &[Mode]) -> Option<Mode> {
    text.parse().ok().filter(|mode| allowed.contains(mode))
}

const fn applies(operation: Operation) -> bool {
    matches!(
        operation,
        Operation::Apply | Operation::ReviewApply | Operation::Rebuild | Operation::GuidedApply
    )
}

#[cfg(test)]
mod tests;
