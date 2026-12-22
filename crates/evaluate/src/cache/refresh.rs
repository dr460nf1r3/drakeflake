//! The fingerprint is the only proof that the data files belong together, so it is removed before
//! the first data file changes and written back last.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::Path;
use std::time::Duration;
use std::{fmt, io};

use super::{Cache, FINGERPRINT_FILE, HOME_FILE_PREFIX, HOME_VALUES_SUFFIX, SKIP_SUFFIX};

pub const LOCK_FILE: &str = ".lock";

const LOCK_POLL: Duration = Duration::from_millis(200);

/// How to react when another process or thread refreshes the same cache.
#[derive(Clone, Copy)]
pub enum Wait<'a> {
    No,
    UnlessCancelled(&'a dyn Fn() -> bool),
}

#[derive(Debug)]
pub enum RefreshError {
    Busy,
    Cancelled,
    Io(io::Error),
}

impl fmt::Display for RefreshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy => f.write_str("another evaluation is refreshing the cache"),
            Self::Cancelled => f.write_str("cancelled while waiting for the cache"),
            Self::Io(error) => write!(f, "cannot lock the cache: {error}"),
        }
    }
}

impl std::error::Error for RefreshError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Busy | Self::Cancelled => None,
        }
    }
}

/// Holds the cache lock. Dropping it without `commit` leaves the cache not current.
#[derive(Debug)]
#[must_use = "dropping the refresh releases the lock at once"]
pub struct Refresh<'a> {
    cache: &'a Cache,
    previous: Option<String>,
    _lock: Option<File>,
}

/// Holds the cache lock for a write outside a refresh, leaving the fingerprint alone.
#[derive(Debug)]
#[must_use = "dropping the lock releases it at once"]
pub struct WriteLock {
    _lock: Option<File>,
}

impl Cache {
    /// Locks the cache and removes its fingerprint.
    pub fn begin_refresh(&self, wait: Wait<'_>) -> Result<Refresh<'_>, RefreshError> {
        let lock = self.lock(wait)?;
        let previous = self.current_fingerprint();

        if let Some(dir) = &self.dir {
            remove_if_present(&dir.join(FINGERPRINT_FILE)).map_err(RefreshError::Io)?;
        }

        Ok(Refresh {
            cache: self,
            previous,
            _lock: lock,
        })
    }

    /// A running refresh may clear or replace the files, so the write is skipped instead of waiting.
    pub fn lock_for_write(&self) -> Result<WriteLock, RefreshError> {
        self.lock(Wait::No).map(|lock| WriteLock { _lock: lock })
    }

    /// Replaces the fingerprint only while the data still belongs to `expected`.
    pub fn adopt(&self, expected: &str, fingerprint: &str) -> Result<bool, RefreshError> {
        let _lock = self.lock(Wait::No)?;

        if self.current_fingerprint().as_deref() != Some(expected) {
            return Ok(false);
        }

        self.write_fingerprint(fingerprint)
            .map_err(RefreshError::Io)?;
        Ok(true)
    }

    fn lock(&self, wait: Wait<'_>) -> Result<Option<File>, RefreshError> {
        let Some(dir) = &self.dir else {
            return Ok(None);
        };

        fs::create_dir_all(dir).map_err(RefreshError::Io)?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(dir.join(LOCK_FILE))
            .map_err(RefreshError::Io)?;

        let mut logged = false;

        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Some(file)),
                Err(TryLockError::Error(error)) => return Err(RefreshError::Io(error)),
                Err(TryLockError::WouldBlock) => match wait {
                    Wait::No => return Err(RefreshError::Busy),
                    Wait::UnlessCancelled(cancelled) if cancelled() => {
                        return Err(RefreshError::Cancelled);
                    }
                    Wait::UnlessCancelled(_) => {
                        if !logged {
                            log::info!("waiting for another evaluation of {}", dir.display());
                            logged = true;
                        }

                        std::thread::sleep(LOCK_POLL);
                    }
                },
            }
        }
    }

    fn write_fingerprint(&self, fingerprint: &str) -> io::Result<()> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };

        drakeflake_fs::atomic_write(&dir.join(FINGERPRINT_FILE), fingerprint)
    }
}

impl Refresh<'_> {
    /// The fingerprint the complete data belonged to when the refresh began.
    #[must_use = "only reads what was found"]
    pub fn previous(&self) -> Option<&str> {
        self.previous.as_deref()
    }

    /// A skip list names what failed for one flake, so another flake starts without it.
    pub fn forget_skips_unless(&self, fingerprint: Option<&str>) -> io::Result<()> {
        if fingerprint.is_some() && self.previous.as_deref() == fingerprint {
            return Ok(());
        }

        let Some(dir) = &self.cache.dir else {
            return Ok(());
        };

        for entry in fs::read_dir(dir)? {
            let entry = entry?;

            if entry.file_name().to_string_lossy().ends_with(SKIP_SUFFIX) {
                log::debug!("forgetting the skip list {}", entry.path().display());
                remove_if_present(&entry.path())?;
            }
        }

        Ok(())
    }

    pub fn commit(self, fingerprint: &str) -> io::Result<()> {
        self.cache.write_fingerprint(fingerprint)
    }

    /// A system refresh does not read Home Manager values, so they must not outlive the old fingerprint.
    pub fn forget_home_values(&self) -> io::Result<()> {
        let Some(dir) = &self.cache.dir else {
            return Ok(());
        };

        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();

            if name.starts_with(HOME_FILE_PREFIX) && name.ends_with(HOME_VALUES_SUFFIX) {
                log::debug!(
                    "forgetting the Home Manager values {}",
                    entry.path().display()
                );
                remove_if_present(&entry.path())?;
            }
        }

        Ok(())
    }

    /// Removes every cached file but the lock.
    pub fn clear(&self) -> io::Result<()> {
        let Some(dir) = &self.cache.dir else {
            return Ok(());
        };

        log::debug!("clearing cache {}", dir.display());

        for entry in fs::read_dir(dir)? {
            let entry = entry?;

            if entry.file_name() == LOCK_FILE {
                continue;
            }

            let path = entry.path();
            if entry.file_type()?.is_dir() {
                fs::remove_dir_all(&path)?;
            } else {
                remove_if_present(&path)?;
            }
        }

        Ok(())
    }
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests;
