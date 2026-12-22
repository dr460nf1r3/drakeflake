use crate::check::{InputUpdate, names};
use crate::error::CheckError;
use crate::health::Health;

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
}

impl State {
    #[must_use = "this only builds the state, the tray shows it"]
    pub(crate) fn from_result(
        result: Result<Vec<InputUpdate>, CheckError>,
        known: &[InputUpdate],
    ) -> Self {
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

    #[must_use = "this only tells whether a check runs"]
    pub fn is_checking(&self) -> bool {
        self.check == CheckStatus::Running
    }

    #[must_use = "this only tells whether the tray should ask for attention"]
    pub const fn needs_attention(&self) -> bool {
        !self.updates.is_empty() || self.health.needs_attention()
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
