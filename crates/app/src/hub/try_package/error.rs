use core::fmt;
use std::path::PathBuf;

use drakeflake_flake::FlakeError;
use drakeflake_fs::DirsError;

use super::super::terminal::LaunchError;

#[derive(Debug)]
pub enum BuildError {
    NotAttribute(String),
    NoCache(DirsError),
    Installable(FlakeError),
    LinkDir {
        dir: PathBuf,
        source: std::io::Error,
    },
    Build(FlakeError),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAttribute(attr) => write!(f, "\"{attr}\" is not a package attribute"),
            Self::NoCache(error) => error.fmt(f),
            Self::Installable(error) | Self::Build(error) => error.fmt(f),
            Self::LinkDir { dir, source } => write!(f, "cannot create {}: {source}", dir.display()),
        }
    }
}

impl core::error::Error for BuildError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NotAttribute(_) => None,
            Self::NoCache(error) => Some(error),
            Self::Installable(error) | Self::Build(error) => Some(error),
            Self::LinkDir { source, dir: _ } => Some(source),
        }
    }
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
