//! Small lists in the state dir that outlive the app.

use std::io;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::CacheRoot;

/// A test hub keeps the file in its temporary folder.
#[cfg(not(test))]
pub fn locate(_caches: &CacheRoot, name: &str) -> Option<PathBuf> {
    drakeflake_fs::state_dir()
        .inspect_err(|error| log::warn!("no state dir for {name}: {error}"))
        .ok()
        .map(|dir| dir.join(name))
}

#[cfg(test)]
pub fn locate(caches: &CacheRoot, name: &str) -> Option<PathBuf> {
    Some(caches.path()?.join(name))
}

pub fn read<T>(path: &Path) -> Vec<T>
where
    T: DeserializeOwned,
{
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                log::warn!("{} is not read: {error}", path.display());
            }

            return Vec::new();
        }
    };

    serde_json::from_str(&text)
        .inspect_err(|error| log::warn!("the list in {} is lost: {error}", path.display()))
        .unwrap_or_default()
}

pub fn update<T>(path: &Path, edit: impl FnOnce(&mut Vec<T>))
where
    T: Serialize + DeserializeOwned,
{
    let mut list = read(path);
    edit(&mut list);
    write(path, &list);
}

pub fn write<T>(path: &Path, list: &[T])
where
    T: Serialize,
{
    let written = serde_json::to_string(list)
        .map_err(io::Error::from)
        .and_then(|text| drakeflake_fs::atomic_write(path, &text));

    if let Err(error) = written {
        log::warn!("cannot write {}: {error}", path.display());
    }
}
