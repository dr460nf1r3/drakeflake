use core::fmt;
use std::collections::BTreeMap;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use crate::tracked::Tracked;

const STORE_FILE: [&str; 2] = ["pulls", "pull-requests.json"];
const UNREADABLE: &str = "unreadable";

type Flakes = BTreeMap<String, Vec<Tracked>>;

/// The tracked pull requests of every flake, in one file the app and the tray share.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Store {
    path: PathBuf,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Loaded {
    pub pulls: Vec<Tracked>,
    /// Where an unreadable file was moved to.
    pub set_aside: Option<PathBuf>,
}

#[derive(Debug)]
pub enum StoreError {
    Io(PathBuf, io::Error),
    Json(serde_json::Error),
}

impl Store {
    #[must_use = "only names the file"]
    pub const fn at(path: PathBuf) -> Self {
        Self { path }
    }

    /// The list in the state folder, shared by the app and the tray.
    pub fn user() -> Result<Self, drakeflake_fs::DirsError> {
        let dir = drakeflake_fs::state_dir()?;

        Ok(Self::at(dir.join(STORE_FILE[0]).join(STORE_FILE[1])))
    }

    /// `flake` is the flake's folder.
    pub fn load(&self, flake: &str) -> Result<Loaded, StoreError> {
        let _lock = self.lock()?;
        let (mut flakes, set_aside) = self.read()?;

        Ok(Loaded {
            pulls: flakes.remove(flake).unwrap_or_default(),
            set_aside,
        })
    }

    /// Reads, edits and writes the file under a lock, and returns the entries after the edit.
    pub fn update(
        &self,
        flake: &str,
        edit: impl FnOnce(&mut Vec<Tracked>),
    ) -> Result<Vec<Tracked>, StoreError> {
        let _lock = self.lock()?;
        let (mut flakes, _) = self.read()?;
        let mut pulls = flakes.remove(flake).unwrap_or_default();
        edit(&mut pulls);

        if !pulls.is_empty() {
            flakes.insert(flake.to_owned(), pulls.clone());
        }

        let text = serde_json::to_string_pretty(&flakes).map_err(StoreError::Json)?;
        drakeflake_fs::atomic_write(&self.path, &text).map_err(|error| self.io(error))?;
        Ok(pulls)
    }

    /// Stores the result of a check. Entries removed or checked again meanwhile stay as they are.
    pub fn merge(&self, flake: &str, checked: Vec<Tracked>) -> Result<Vec<Tracked>, StoreError> {
        self.update(flake, |stored| {
            for entry in checked {
                if let Some(known) = stored
                    .iter_mut()
                    .find(|known| known.is(&entry.repo, entry.number))
                    && known.checked_at <= entry.checked_at
                {
                    let announced = known.announced || entry.announced;
                    *known = Tracked { announced, ..entry };
                }
            }
        })
    }

    fn read(&self) -> Result<(Flakes, Option<PathBuf>), StoreError> {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok((Flakes::new(), None));
            }
            Err(error) => return Err(self.io(error)),
        };

        match serde_json::from_str(&text) {
            Ok(flakes) => Ok((flakes, None)),
            Err(error) => {
                let aside = self.path.with_extension(UNREADABLE);
                log::warn!(
                    "{} cannot be read, moving it to {}: {error}",
                    self.path.display(),
                    aside.display()
                );

                std::fs::rename(&self.path, &aside).map_err(|cause| self.io(cause))?;
                Ok((Flakes::new(), Some(aside)))
            }
        }
    }

    /// Held until the returned file is dropped.
    fn lock(&self) -> Result<File, StoreError> {
        let lock = || {
            if let Some(parent) = self.path.parent() {
                std::fs::create_dir_all(parent)?;
            }

            let file = File::options()
                .create(true)
                .append(true)
                .open(lock_path(&self.path))?;

            file.lock()?;
            Ok(file)
        };

        lock().map_err(|error| self.io(error))
    }

    fn io(&self, error: io::Error) -> StoreError {
        StoreError::Io(self.path.clone(), error)
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(path, error) => write!(f, "Cannot use {}: {error}", path.display()),
            Self::Json(error) => write!(f, "Cannot store the pull requests: {error}"),
        }
    }
}

impl core::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Io(_, error) => Some(error),
            Self::Json(error) => Some(error),
        }
    }
}

fn lock_path(path: &Path) -> PathBuf {
    path.with_extension("lock")
}

#[cfg(test)]
mod tests;
