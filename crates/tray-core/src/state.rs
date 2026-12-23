use drakeflake_config::Targets;

use crate::check::{CheckResult, InputUpdate, names};
use crate::fleet::FleetState;
use crate::health::Health;
use crate::pulls::PullsState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Check,
    Quit,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum CheckStatus {
    #[default]
    Never,
    Running,
    Done,
    Failed(String),
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct State {
    pub updates: Vec<InputUpdate>,
    pub check: CheckStatus,
    pub health: Health,
    pub fleet: FleetState,
    pub pulls: PullsState,
    /// The names of the saved flakes, empty while there is only one.
    pub targets: Vec<String>,
}

impl State {
    #[must_use = "this only builds the state, the tray shows it"]
    pub(crate) fn from_result(result: CheckResult, known: &[InputUpdate]) -> Self {
        match result {
            Ok(updates) => Self {
                updates,
                check: CheckStatus::Done,
                ..Self::default()
            },
            Err(error) => Self {
                updates: known.to_vec(),
                check: CheckStatus::Failed(error.to_string()),
                ..Self::default()
            },
        }
    }

    /// `true` when the names changed.
    pub(crate) fn list_targets(&mut self, saved: &Targets) -> bool {
        let names: Vec<String> = saved.iter().map(|target| target.name.to_string()).collect();
        let names = if names.len() > 1 { names } else { Vec::new() };
        let changed = self.targets != names;
        self.targets = names;

        changed
    }

    #[must_use = "this only tells whether a check runs"]
    pub fn is_checking(&self) -> bool {
        self.check == CheckStatus::Running
    }

    #[must_use = "this only tells whether the tray should ask for attention"]
    pub fn needs_attention(&self) -> bool {
        !self.updates.is_empty()
            || self.health.needs_attention()
            || self.fleet.needs_attention()
            || self.pulls.needs_attention()
    }

    /// Health findings first, then the fleet of each checked flake and the pull requests.
    #[must_use = "this only builds the notes"]
    pub fn notes(&self) -> Vec<String> {
        let mut notes = self.health.notes();
        notes.extend(self.fleet.notes());
        notes.extend(self.pulls.notes());
        notes
    }

    #[must_use = "this only formats the summary"]
    pub fn summary(&self) -> String {
        match &self.check {
            CheckStatus::Running => "Checking for updates…".to_owned(),
            CheckStatus::Failed(error) => format!("Could not check for updates: {error}"),
            CheckStatus::Done | CheckStatus::Never if !self.updates.is_empty() => {
                format!("Updates available: {}", names(&self.updates))
            }
            CheckStatus::Done => "Your flake inputs are up to date.".to_owned(),
            CheckStatus::Never => "Checks your flake inputs for updates.".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests;
