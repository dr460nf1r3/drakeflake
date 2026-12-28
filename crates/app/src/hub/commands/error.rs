use core::fmt;
use std::path::PathBuf;

use drakeflake_fs::DirsError;
use drakeflake_request::RequestError;
use thiserror::Error;

use super::super::HubError;
use super::super::try_package::BuildError;

#[derive(Debug, Error)]
pub(super) enum LocatorError {
    #[error("{}", HubError::NoTarget)]
    NoTarget,
    #[error("{0}")]
    Build(BuildError),
    #[error("nix-index has no nix-locate")]
    NoLocate,
}

#[derive(Debug)]
pub(super) enum DownloadError {
    NoCache(DirsError),
    CreateDir {
        dir: PathBuf,
        source: std::io::Error,
    },
    Request(RequestError),
    Rename(std::io::Error),
}

impl fmt::Display for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCache(error) => error.fmt(f),
            Self::CreateDir { dir, source } => {
                write!(f, "cannot create {}: {source}", dir.display())
            }
            Self::Request(error) => error.fmt(f),
            Self::Rename(error) => error.fmt(f),
        }
    }
}
