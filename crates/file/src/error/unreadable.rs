use std::path::PathBuf;

use drakeflake_state::StateError;
use thiserror::Error;

/// A file of a write plan whose settings could not be loaded again.
#[derive(Debug, Error)]
#[error("cannot write the settings: {path}: {source}")]
pub struct UnreadableState {
    pub path: PathBuf,
    pub source: StateError,
}
