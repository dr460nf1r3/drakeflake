use core::fmt;
use std::path::PathBuf;

use drakeflake_flake::FlakeError;
use drakeflake_fs::DirsError;
use thiserror::Error;

use super::super::terminal::LaunchError;

#[derive(Debug, Error)]
pub enum BuildError {
    #[error("\"{0}\" is not a package attribute")]
    NotAttribute(String),
    #[error("{0}")]
    NoCache(#[source] DirsError),
    #[error("{0}")]
    Installable(#[source] FlakeError),
    #[error("cannot create {dir}: {source}")]
    LinkDir {
        dir: PathBuf,
        source: std::io::Error,
    },
    #[error("{0}")]
    Build(#[source] FlakeError),
}

/// Why a program the app needs is neither installed nor built.
#[derive(Debug, Error)]
pub enum ToolError {
    #[error("{0} is not installed, and no flake is loaded to get it from.")]
    NoTarget(&'static str),
    #[error("The package {0} has no program of that name.")]
    NoProgram(&'static str),
    #[error("Cannot get {name}: {source}")]
    Build {
        name: &'static str,
        source: BuildError,
    },
}

#[derive(Debug)]
pub(super) enum TryError {
    Build { attr: String, source: BuildError },
    Start { name: String, source: LaunchError },
    Terminal { attr: String, source: LaunchError },
}

impl fmt::Display for TryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Build { attr, source } => write!(f, "Could not build {attr} to try it: {source}"),
            Self::Start { name, source } => write!(f, "Could not start {name}: {source}"),
            Self::Terminal { attr, source } => {
                write!(f, "Could not open a terminal to try {attr}: {source}")
            }
        }
    }
}
