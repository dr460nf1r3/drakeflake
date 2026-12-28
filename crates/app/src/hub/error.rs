use core::error::Error;

use drakeflake_file::FileError;
use drakeflake_state::StateError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum HubError {
    #[error("Another operation is still running")]
    Busy,
    #[error("No system is selected yet")]
    NoTarget,
    #[error("The flake is not a local folder")]
    NoLocalFlake,
    #[error("{0}")]
    Invalid(String),
    #[error("{0}")]
    Library(#[source] Box<dyn Error + Send + Sync>),
}

impl HubError {
    pub fn invalid(reason: impl Into<String>) -> Self {
        Self::Invalid(reason.into())
    }
}

impl From<FileError> for HubError {
    fn from(error: FileError) -> Self {
        if matches!(error, FileError::NoLocalFlake) {
            Self::NoLocalFlake
        } else {
            Self::Library(Box::new(error))
        }
    }
}

/// The library error says what is wrong. What the user can do about it belongs here.
pub fn state_failure(error: &StateError) -> String {
    match error {
        StateError::NotGenerated(_) => {
            format!("{error}. Move or rename it, or choose another output file in Settings.")
        }
        StateError::Corrupt(_) | StateError::Read { path: _, source: _ } => error.to_string(),
    }
}

#[cfg(test)]
mod tests;
