//! Staged edits outlive the app, one file per flake and host.

use std::path::{Path, PathBuf};

use super::StagedChanges;
use crate::{resolve_existing, staged_dir};

#[derive(Debug, PartialEq, Eq)]
pub enum StagedSource {
    Current,
    /// Written under the unresolved flake path by older versions. Remove it once merged.
    Legacy(PathBuf),
}

#[derive(Debug)]
pub struct StoredStaged {
    pub changes: StagedChanges,
    pub source: StagedSource,
}

enum Read {
    Missing,
    Unreadable,
    Found(Box<StagedChanges>),
}

/// `None` when no state folder is usable, so nothing is kept.
#[must_use = "only computes the path"]
pub fn staged_file(flake: &str, host: &str) -> Option<PathBuf> {
    staged_path(&staged_key(flake, host))
}

/// Reads the edits kept in `file`, or those kept under the legacy key for the same target.
#[must_use = "the edits are only read"]
pub fn read_staged(flake: &str, host: &str, file: &Path) -> Option<StoredStaged> {
    match read(file) {
        Read::Found(changes) => Some(StoredStaged {
            changes: *changes,
            source: StagedSource::Current,
        }),
        Read::Missing => {
            let legacy = legacy_staged_file(flake, host)?;

            match read(&legacy) {
                Read::Found(changes) => Some(StoredStaged {
                    changes: *changes,
                    source: StagedSource::Legacy(legacy),
                }),
                Read::Missing | Read::Unreadable => None,
            }
        }
        Read::Unreadable => None,
    }
}

pub fn remove_migrated(legacy: &Path) {
    if let Err(error) = std::fs::remove_file(legacy)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        log::warn!(
            "cannot remove the migrated staged edits {}: {error}",
            legacy.display()
        );
    }
}

#[must_use = "only builds the key"]
pub fn staged_key(flake: &str, host: &str) -> String {
    let dir = resolve_existing(Path::new(flake.trim()));
    format!("{}#{}", dir.display(), host)
}

fn legacy_staged_file(flake: &str, host: &str) -> Option<PathBuf> {
    let key = format!("{}#{}", flake.trim(), host);
    (key != staged_key(flake, host))
        .then(|| staged_path(&key))
        .flatten()
}

fn read(file: &Path) -> Read {
    match StagedChanges::load(file) {
        Ok(Some(found)) => Read::Found(Box::new(found)),
        Ok(None) => Read::Missing,
        Err(error) => {
            log::warn!("cannot read the staged edits {}: {error}", file.display());
            Read::Unreadable
        }
    }
}

fn staged_path(key: &str) -> Option<PathBuf> {
    let dir = staged_dir()
        .inspect_err(|err| log::warn!("staged edits are not kept: {err}"))
        .ok()?;

    Some(dir.join(format!("{}.json", drakeflake_fs::fnv1a_hex(key.as_bytes()))))
}
