use std::sync::Arc;

use drakeflake_flake::{FlakeError, LockError};
use drakeflake_state::StateError;
use thiserror::Error;

use super::super::HubError;
use super::super::error::state_failure;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CommandLookupError {
    #[error("the nix-index database is missing")]
    MissingIndex,
    #[error("Type the name of a program, e.g. rg")]
    NotAProgramName,
    #[error("{0}")]
    Run(#[from] drakeflake_exec::ExecError),
    #[error("{0}")]
    Failed(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("not a rebuild mode")]
pub struct UnknownMode;

/// Cloned because one answer goes to every option model.
#[derive(Debug, Clone, Error)]
pub enum EvalError {
    #[error("{}", HubError::NoTarget)]
    NoTarget,
    #[error("the value was not evaluated")]
    NotEvaluated,
    #[error("{0}")]
    Flake(#[source] Arc<FlakeError>),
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

#[derive(Debug, Error)]
pub enum ManagedError {
    #[error("{0}")]
    File(#[source] HubError),
    #[error("{}", state_failure(.0))]
    State(#[source] StateError),
}

#[derive(Debug, Error)]
pub enum LockReadError {
    #[error("Flake inputs can only be managed for a local flake directory.")]
    NotLocal,
    #[error("{0}")]
    Read(#[source] LockError),
}
