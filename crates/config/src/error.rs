use core::fmt;
use std::io;
use std::path::PathBuf;

use drakeflake_fs::DirsError;

#[derive(Debug)]
pub enum ConfigError {
    Dirs(DirsError),
    Read {
        path: PathBuf,
        source: io::Error,
    },
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    CreateDir {
        path: PathBuf,
        source: io::Error,
    },
    Encode(toml::ser::Error),
    Write {
        path: PathBuf,
        source: io::Error,
    },
    UnreadableExisting {
        path: PathBuf,
        source: io::Error,
    },
    UnparsableExisting {
        path: PathBuf,
        source: toml::de::Error,
    },
    WouldLose {
        path: PathBuf,
        lost: Vec<String>,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dirs(error) => error.fmt(f),
            Self::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Self::Parse { path, source } => write!(f, "cannot parse {}: {source}", path.display()),
            Self::CreateDir { path, source } => {
                write!(f, "cannot create {}: {source}", path.display())
            }
            Self::Encode(source) => write!(f, "cannot encode config: {source}"),
            Self::Write { path, source } => write!(f, "cannot write {}: {source}", path.display()),
            Self::UnreadableExisting { path, source } => write!(
                f,
                "{} exists but cannot be read, so settings are not saved: {source}",
                path.display()
            ),
            Self::UnparsableExisting { path, source } => write!(
                f,
                "{} exists but cannot be parsed, so settings are not saved: {source}",
                path.display()
            ),
            Self::WouldLose { path, lost } => write!(
                f,
                "{} holds settings that saving would lose, so settings are not saved. {}",
                path.display(),
                lost.join(" ")
            ),
        }
    }
}

impl core::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Dirs(error) => error.source(),
            Self::Read { path: _, source }
            | Self::CreateDir { path: _, source }
            | Self::Write { path: _, source }
            | Self::UnreadableExisting { path: _, source } => Some(source),
            Self::Parse { path: _, source } | Self::UnparsableExisting { path: _, source } => {
                Some(source)
            }
            Self::Encode(source) => Some(source),
            Self::WouldLose { path: _, lost: _ } => None,
        }
    }
}

impl From<DirsError> for ConfigError {
    fn from(error: DirsError) -> Self {
        Self::Dirs(error)
    }
}
