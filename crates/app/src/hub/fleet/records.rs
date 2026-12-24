//! The roll back records of every flake, in one file of the state dir.

use core::fmt;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use drakeflake_fleet::{RollbackRecord, RollbackRecords};

use crate::hub::CacheRoot;

const RECORDS_FILE: [&str; 2] = ["fleet", "rollback.json"];

pub type NodeRecords = BTreeMap<String, RollbackRecord>;

/// Where the records live. A test hub keeps them in its temporary cache folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordFile {
    path: PathBuf,
}

#[derive(Debug)]
pub enum RecordError {
    /// The file exists but does not parse. Writing would drop the records of every other node.
    Unreadable(PathBuf, serde_json::Error),
    Read(PathBuf, io::Error),
    Write(PathBuf, io::Error),
}

impl RecordFile {
    #[cfg(not(test))]
    pub fn for_hub(_caches: &CacheRoot) -> Option<Self> {
        let dir = drakeflake_fs::state_dir()
            .inspect_err(|error| {
                log::warn!("no state dir for the fleet roll back records: {error}");
            })
            .ok()?;

        Some(Self::at(dir.join(RECORDS_FILE[0]).join(RECORDS_FILE[1])))
    }

    #[cfg(test)]
    pub fn for_hub(caches: &CacheRoot) -> Option<Self> {
        Some(Self::at(
            caches.path()?.join(RECORDS_FILE[0]).join(RECORDS_FILE[1]),
        ))
    }

    pub const fn at(path: PathBuf) -> Self {
        Self { path }
    }

    /// No file means no records.
    pub fn read(&self) -> Result<RollbackRecords, RecordError> {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(RollbackRecords::default());
            }
            Err(error) => return Err(RecordError::Read(self.path.clone(), error)),
        };

        RollbackRecords::from_json(&text)
            .map_err(|error| RecordError::Unreadable(self.path.clone(), error))
    }

    /// Reads, edits and writes the whole file, and returns the records of `flake` after the edit.
    pub fn update(
        &self,
        flake: &str,
        edit: impl FnOnce(&mut RollbackRecords),
    ) -> Result<NodeRecords, RecordError> {
        let mut records = self.read()?;
        edit(&mut records);

        let text = records
            .to_json()
            .map_err(|error| RecordError::Unreadable(self.path.clone(), error))?;

        let write_error = |error| RecordError::Write(self.path.clone(), error);

        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent).map_err(write_error)?;
        }

        drakeflake_fs::atomic_write(&self.path, &text).map_err(write_error)?;

        Ok(records.of_flake(flake))
    }

    /// The records of `flake`, or none when the file cannot be read.
    pub fn of_flake(&self, flake: &str) -> NodeRecords {
        self.read()
            .inspect_err(|error| log::warn!("{error}"))
            .map(|records| records.of_flake(flake))
            .unwrap_or_default()
    }
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(path, error) => write!(
                f,
                "The roll back records in {} cannot be read: {error}. Move the file away to deploy again.",
                path.display()
            ),
            Self::Read(path, error) => write!(f, "Cannot read {}: {error}", path.display()),
            Self::Write(path, error) => write!(f, "Cannot write {}: {error}", path.display()),
        }
    }
}

impl core::error::Error for RecordError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Unreadable(_, error) => Some(error),
            Self::Read(_, error) | Self::Write(_, error) => Some(error),
        }
    }
}

/// The records are keyed by the folder colmena runs in.
pub fn flake_key(dir: &Path) -> String {
    dir.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_cannot_be_read_is_not_named_as_a_failed_write() {
        let dir = tempfile::tempdir().unwrap();
        let error = RecordFile::at(dir.path().to_owned()).read().unwrap_err();

        assert!(error.to_string().starts_with("Cannot read "), "{error}");
    }
}
