use core::error::Error;
use core::fmt;

use drakeflake_file::FileError;
use drakeflake_state::StateError;

#[derive(Debug)]
pub enum HubError {
    Busy,
    NoTarget,
    NoLocalFlake,
    Invalid(String),
    Library(Box<dyn Error + Send + Sync>),
}

impl HubError {
    pub fn invalid(reason: impl Into<String>) -> Self {
        Self::Invalid(reason.into())
    }
}

impl fmt::Display for HubError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => f.write_str("Another operation is still running"),
            Self::NoTarget => f.write_str("No system is selected yet"),
            Self::NoLocalFlake => f.write_str("The flake is not a local folder"),
            Self::Invalid(reason) => f.write_str(reason),
            Self::Library(error) => error.fmt(f),
        }
    }
}

impl Error for HubError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Library(error) => Some(error.as_ref()),
            Self::Busy | Self::NoTarget | Self::NoLocalFlake | Self::Invalid(_) => None,
        }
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
