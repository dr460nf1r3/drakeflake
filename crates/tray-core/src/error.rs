use core::fmt;

use drakeflake_flake::{FlakeError, LockError};

#[derive(Debug)]
pub enum CheckError {
    NotLocal,
    Lock(LockError),
    /// No input of the flake answered. Holds the first reason.
    Unreachable(String),
    Lost,
}

#[derive(Debug)]
pub enum EvaluationError {
    Flake(FlakeError),
    Incomplete,
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocal => f.write_str("the configured flake is not a local directory"),
            Self::Lock(error) => error.fmt(f),
            Self::Unreachable(reason) => f.write_str(reason),
            Self::Lost => f.write_str("the update check stopped without a result"),
        }
    }
}

impl fmt::Display for EvaluationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Flake(error) => error.fmt(f),
            Self::Incomplete => f.write_str("some parts could not be evaluated (see the log)"),
        }
    }
}

impl core::error::Error for CheckError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Lock(error) => error.source(),
            Self::NotLocal | Self::Unreachable(_) | Self::Lost => None,
        }
    }
}

impl core::error::Error for EvaluationError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Flake(error) => error.source(),
            Self::Incomplete => None,
        }
    }
}

impl From<LockError> for CheckError {
    fn from(error: LockError) -> Self {
        Self::Lock(error)
    }
}

impl From<FlakeError> for EvaluationError {
    fn from(error: FlakeError) -> Self {
        Self::Flake(error)
    }
}
