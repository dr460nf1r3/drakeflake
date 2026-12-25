use core::fmt;
use std::sync::Arc;

use drakeflake_flake::{FlakeError, LockError};
use drakeflake_state::StateError;

use super::super::HubError;
use super::super::error::state_failure;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandLookupError {
    MissingIndex,
    NotAProgramName,
    Run(drakeflake_exec::ExecError),
    Failed(String),
}

impl fmt::Display for CommandLookupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingIndex => f.write_str("the nix-index database is missing"),
            Self::NotAProgramName => f.write_str("Type the name of a program, e.g. rg"),
            Self::Run(error) => error.fmt(f),
            Self::Failed(reason) => f.write_str(reason),
        }
    }
}

impl core::error::Error for CommandLookupError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Run(error) => Some(error),
            Self::MissingIndex | Self::NotAProgramName | Self::Failed(_) => None,
        }
    }
}

impl From<drakeflake_exec::ExecError> for CommandLookupError {
    fn from(error: drakeflake_exec::ExecError) -> Self {
        Self::Run(error)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownMode;

impl fmt::Display for UnknownMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not a rebuild mode")
    }
}

impl core::error::Error for UnknownMode {}

/// Cloned because one answer goes to every option model.
#[derive(Debug, Clone)]
pub enum EvalError {
    NoTarget,
    NotEvaluated,
    Flake(Arc<FlakeError>),
}

impl EvalError {
    pub fn is_cancelled(&self) -> bool {
        matches!(self, Self::Flake(error) if error.is_cancelled())
    }
}

impl From<FlakeError> for EvalError {
    fn from(error: FlakeError) -> Self {
        Self::Flake(Arc::new(error))
    }
}

impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTarget => HubError::NoTarget.fmt(f),
            Self::NotEvaluated => f.write_str("the value was not evaluated"),
            Self::Flake(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for EvalError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Flake(error) => Some(error.as_ref()),
            Self::NoTarget | Self::NotEvaluated => None,
        }
    }
}

#[derive(Debug)]
pub enum ManagedError {
    File(HubError),
    State(StateError),
}

impl fmt::Display for ManagedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File(error) => error.fmt(f),
            Self::State(error) => f.write_str(&state_failure(error)),
        }
    }
}

impl core::error::Error for ManagedError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::File(error) => Some(error),
            Self::State(error) => Some(error),
        }
    }
}

#[derive(Debug)]
pub enum LockReadError {
    NotLocal,
    Read(LockError),
}

impl fmt::Display for LockReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocal => {
                f.write_str("Flake inputs can only be managed for a local flake directory.")
            }
            Self::Read(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for LockReadError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Read(error) => Some(error),
            Self::NotLocal => None,
        }
    }
}
