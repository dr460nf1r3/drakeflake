use std::path::PathBuf;
use std::{fmt, io};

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

impl std::error::Error for IndexError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { path: _, source } => Some(source),
            Self::Json(source) => Some(source),
            Self::Format(_) => None,
        }
    }
}
