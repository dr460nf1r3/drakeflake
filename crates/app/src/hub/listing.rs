#[cfg(test)]
mod tests;

use std::fs::{DirEntry, ReadDir};
use std::io::ErrorKind;
use std::path::Path;

/// A missing folder is a normal empty answer, so only other errors are logged.
pub fn list(dir: &Path) -> Option<ReadDir> {
    std::fs::read_dir(dir)
        .inspect_err(|err| {
            if err.kind() != ErrorKind::NotFound {
                log::warn!("cannot list {}: {err}", dir.display());
            }
        })
        .ok()
}

pub fn readable(entries: ReadDir, dir: &Path) -> impl Iterator<Item = DirEntry> + '_ {
    entries.filter_map(move |entry| {
        entry
            .inspect_err(|err| log::warn!("cannot read an entry of {}: {err}", dir.display()))
            .ok()
    })
}
