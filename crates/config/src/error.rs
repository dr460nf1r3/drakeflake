use std::io;
use std::path::PathBuf;

use drakeflake_fs::DirsError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error(transparent)]
    Dirs(#[from] DirsError),
    #[error("cannot read {path}: {source}")]
    Read { path: PathBuf, source: io::Error },
    #[error("cannot parse {path}: {source}")]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error("cannot create {path}: {source}")]
    CreateDir { path: PathBuf, source: io::Error },
    #[error("cannot encode config: {0}")]
    Encode(#[source] toml::ser::Error),
    #[error("cannot write {path}: {source}")]
    Write { path: PathBuf, source: io::Error },
    #[error("{path} exists but cannot be read, so settings are not saved: {source}")]
    UnreadableExisting { path: PathBuf, source: io::Error },
    #[error("{path} exists but cannot be parsed, so settings are not saved: {source}")]
    UnparsableExisting {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error(
        "{path} holds settings that saving would lose, so settings are not saved. {}",
        .lost.join(" ")
    )]
    WouldLose { path: PathBuf, lost: Vec<String> },
}
