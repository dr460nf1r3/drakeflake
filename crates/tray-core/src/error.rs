use drakeflake_flake::{FlakeError, LockError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CheckError {
    #[error("the configured flake is not a local directory")]
    NotLocal,
    #[error(transparent)]
    Lock(#[from] LockError),
    /// No input of the flake answered. Holds the first reason.
    #[error("{0}")]
    Unreachable(String),
    #[error("the update check stopped without a result")]
    Lost,
}

#[derive(Debug, Error)]
pub enum EvaluationError {
    #[error(transparent)]
    Flake(#[from] FlakeError),
    #[error("some parts could not be evaluated (see the log)")]
    Incomplete,
}
