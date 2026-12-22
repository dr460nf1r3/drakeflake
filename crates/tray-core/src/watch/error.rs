use core::fmt;
use std::path::PathBuf;

/// The causes are OS or `notify` errors that differ per platform, so they are kept as text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchError {
    Unavailable(String),
    Folder { path: PathBuf, reason: String },
    Missing(PathBuf),
    Events(String),
    Ended,
}

impl fmt::Display for WatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(reason) => write!(f, "the file watch is unavailable: {reason}"),
            Self::Folder { path, reason } => {
                write!(f, "cannot watch {}: {reason}", path.display())
            }
            Self::Missing(path) => write!(f, "{} does not exist", path.display()),
            Self::Events(reason) => write!(f, "reading file events failed: {reason}"),
            Self::Ended => f.write_str("the file event stream ended"),
        }
    }
}

impl core::error::Error for WatchError {}
