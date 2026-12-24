//! Without a usable `HOME` files go to a private folder in the temp dir or nowhere, never to a shared place.

mod atomic;
mod env;
mod hash;
mod lock;
mod private;
mod program;

use core::fmt;
use std::io;
use std::path::PathBuf;

pub use atomic::{
    NewFile, PendingWrite, PublishedWrite, atomic_write, prepare_write, sibling, stage,
};
use env::{Env, Kind};
pub use hash::{fnv1a, fnv1a_from, fnv1a_hex};
pub use lock::lock_beside;
pub use program::{find_in_path, is_executable_file};

#[derive(Debug)]
pub struct DirsError {
    path: PathBuf,
    reason: Unsafe,
}

#[derive(Debug)]
enum Unsafe {
    Create(io::Error),
    Inspect(io::Error),
    NotAFolder,
    OtherOwner,
    OpenToOthers,
}

impl fmt::Display for Unsafe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Create(err) => write!(f, "cannot be created ({err})"),
            Self::Inspect(err) => write!(f, "cannot be inspected ({err})"),
            Self::NotAFolder => f.write_str("is not a real folder"),
            Self::OtherOwner => f.write_str("belongs to another user"),
            Self::OpenToOthers => f.write_str("can be entered by other users"),
        }
    }
}

impl fmt::Display for DirsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "no safe place for the app's files: {} {}",
            self.path.display(),
            self.reason
        )
    }
}

impl core::error::Error for DirsError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match &self.reason {
            Unsafe::Create(err) | Unsafe::Inspect(err) => Some(err),
            Unsafe::NotAFolder | Unsafe::OtherOwner | Unsafe::OpenToOthers => None,
        }
    }
}

#[must_use = "only reads the environment"]
pub fn home_dir() -> Option<PathBuf> {
    Env::from_process().home()
}

#[must_use = "only reads the environment"]
pub fn config_home() -> Option<PathBuf> {
    Env::from_process().base(Kind::Config)
}

pub fn config_dir() -> Result<PathBuf, DirsError> {
    Env::from_process().app_dir(Kind::Config)
}

pub fn state_dir() -> Result<PathBuf, DirsError> {
    Env::from_process().app_dir(Kind::State)
}

pub fn cache_dir() -> Result<PathBuf, DirsError> {
    Env::from_process().app_dir(Kind::Cache)
}

pub fn runtime_dir() -> Result<PathBuf, DirsError> {
    Env::from_process().runtime()
}
