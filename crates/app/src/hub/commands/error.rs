use core::fmt;
use std::path::PathBuf;

use drakeflake_exec::ExecError;
use drakeflake_fs::DirsError;

use super::super::HubError;
use super::super::try_package::BuildError;

#[derive(Debug)]
pub(super) enum LocatorError {
    NoTarget,
    Build(BuildError),
    NoLocate,
}

impl fmt::Display for LocatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTarget => HubError::NoTarget.fmt(f),
            Self::Build(error) => error.fmt(f),
            Self::NoLocate => f.write_str("nix-index has no nix-locate"),
        }
    }
}

#[derive(Debug)]
pub(super) enum DownloadError {
    NoCache(DirsError),
    CreateDir {
        dir: PathBuf,
        source: std::io::Error,
    },
    Run(ExecError),
    Failed(String),
    Rename(std::io::Error),
}

impl fmt::Display for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCache(error) => error.fmt(f),
            Self::CreateDir { dir, source } => {
                write!(f, "cannot create {}: {source}", dir.display())
            }
            Self::Run(error) => error.fmt(f),
            Self::Failed(stderr) => f.write_str(stderr),
            Self::Rename(error) => error.fmt(f),
        }
    }
}
