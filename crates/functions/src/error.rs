use core::fmt;
use std::io;
use std::path::PathBuf;

use crate::index::FORMAT_VERSION;

#[derive(Debug)]
pub enum IndexError {
    Read { path: PathBuf, source: io::Error },
    Json(serde_json::Error),
    Format(u32),
}

impl fmt::Display for IndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Self::Json(source) => write!(f, "the function index is not valid JSON: {source}"),
            Self::Format(found) => write!(
                f,
                "the function index has format {found}, this program reads format {FORMAT_VERSION}"
            ),
        }
    }
}

impl core::error::Error for IndexError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Read { path: _, source } => Some(source),
            Self::Json(source) => Some(source),
            Self::Format(_) => None,
        }
    }
}
