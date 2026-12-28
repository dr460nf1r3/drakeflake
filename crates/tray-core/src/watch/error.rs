use std::path::PathBuf;

use thiserror::Error;

/// The causes are OS or `notify` errors that differ per platform, so they are kept as text.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WatchError {
    #[error("the file watch is unavailable: {0}")]
    Unavailable(String),
    #[error("cannot watch {path}: {reason}")]
    Folder { path: PathBuf, reason: String },
    #[error("{0} does not exist")]
    Missing(PathBuf),
    #[error("reading file events failed: {0}")]
    Events(String),
    #[error("the file event stream ended")]
    Ended,
}
