use std::io;
use std::path::PathBuf;

use thiserror::Error;

use crate::index::FORMAT_VERSION;

#[derive(Debug, Error)]
pub enum IndexError {
    #[error("cannot read {path}: {source}")]
    Read { path: PathBuf, source: io::Error },
    #[error("the function index is not valid JSON: {0}")]
    Json(#[source] serde_json::Error),
    #[error("the function index has format {0}, this program reads format {FORMAT_VERSION}")]
    Format(u32),
}
