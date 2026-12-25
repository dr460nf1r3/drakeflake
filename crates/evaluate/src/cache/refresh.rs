//! The fingerprint is the only proof that the data files belong together, so it is removed before
//! the first data file changes and written back last.

use core::fmt;
use core::time::Duration;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;

use drakeflake_flake::Target;
use drakeflake_fs::{PendingWrite, PublishedWrite, fnv1a_hex, prepare_write};
use drakeflake_store::option_names;

use super::{
    Cache, FINGERPRINT_FILE, HOME_FILE_PREFIX, HOME_USERS_FILE, OPTIONS_FILE, OPTIONS_LOCK_FILE,
    SKIP_SUFFIX, VALUES_FILE, VALUES_SKIP_FILE, before_file, old_skip_file, remove_if_present,
};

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

impl core::error::Error for RefreshError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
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

impl<'a> Refresh<'a> {
    /// The slow part of `commit`, so the caller can publish the result under its own locks.
    pub fn stage_commit(self, fingerprint: &str) -> io::Result<StagedCommit<'a>> {
        let pending = match &self.cache.dir {
            Some(dir) => Some(prepare_write(&dir.join(FINGERPRINT_FILE), fingerprint)?),
            None => None,
        };

        Ok(StagedCommit {
            refresh: self,
            pending,
        })
    }

    /// The fingerprint the complete data belonged to when the refresh began.
    #[must_use = "only reads what was found"]
    pub fn previous(&self) -> Option<&str> {
        self.previous.as_deref()
    }

    /// A skip list names what failed for one flake. Those of values are set aside to be checked, the others go.
    pub fn forget_skips_unless(&self, fingerprint: Option<&str>) -> io::Result<()> {
        if fingerprint.is_some() && self.previous.as_deref() == fingerprint {
            return Ok(());
        }

        let Some(dir) = &self.cache.dir else {
            return Ok(());
        };

        for entry in fs::read_dir(dir)? {
            let entry = entry?;

            let name = entry.file_name();
            let name = name.to_string_lossy();

            if !name.ends_with(SKIP_SUFFIX) {
                continue;
            }

            if name.ends_with(VALUES_SKIP_FILE) {
                log::debug!("setting the skip list {} aside", entry.path().display());
                fs::rename(entry.path(), dir.join(old_skip_file(&name)))?;
            } else {
                log::debug!("forgetting the skip list {}", entry.path().display());
                remove_if_present(&entry.path())?;
            }
        }

        Ok(())
    }

    pub fn commit(self, fingerprint: &str) -> io::Result<()> {
        self.stage_commit(fingerprint)?.publish()?.sync()
    }

    /// A system refresh does not read Home Manager users and values, so they must not outlive the old fingerprint.
    pub fn forget_home(&self) -> io::Result<()> {
        let Some(dir) = &self.cache.dir else {
            return Ok(());
        };

        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();

            if is_home_file(&name, VALUES_FILE) || name == HOME_USERS_FILE {
                log::debug!(
                    "forgetting the Home Manager data {}",
                    entry.path().display()
                );
                remove_if_present(&entry.path())?;
            }
        }

        Ok(())
    }

    /// Keeps the names of the cached options when the inputs changed since they were read, so a later look can tell which are new.
    pub fn keep_names_before_update(&self, target: &Target) -> io::Result<()> {
        let (Some(dir), Some(flake)) = (&self.cache.dir, target.local_dir()) else {
            return Ok(());
        };

        let lock = match fs::read(flake.join("flake.lock")) {
            Ok(lock) => fnv1a_hex(&lock),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error),
        };

        let cached = self.cache.read(OPTIONS_LOCK_FILE);

        if cached.as_deref() == Some(lock.as_str()) {
            return Ok(());
        }

        if cached.is_some() {
            for entry in fs::read_dir(dir)? {
                let name = entry?.file_name();
                let name = name.to_string_lossy();

                if (is_home_file(&name, OPTIONS_FILE) || name == OPTIONS_FILE)
                    && let Some(names) = self.cache.read_parsed(&name, option_names)
                {
                    self.cache.write_list(&before_file(&name), &names)?;
                }
            }
        }

        self.cache.write(OPTIONS_LOCK_FILE, &lock)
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

/// The new fingerprint is written and synced but not in place. Dropping it removes the file.
#[derive(Debug)]
#[must_use = "dropping it leaves the cache not current"]
pub struct StagedCommit<'a> {
    refresh: Refresh<'a>,
    pending: Option<PendingWrite>,
}

/// Keeps the cache lock until the folder holding the fingerprint is synced.
#[derive(Debug)]
#[must_use = "the fingerprint survives a crash only after `sync`"]
pub struct PublishedCommit<'a> {
    _refresh: Refresh<'a>,
    published: Option<PublishedWrite>,
}

impl<'a> StagedCommit<'a> {
    pub fn publish(self) -> io::Result<PublishedCommit<'a>> {
        let published = self.pending.map(PendingWrite::publish).transpose()?;

        Ok(PublishedCommit {
            _refresh: self.refresh,
            published,
        })
    }
}

impl PublishedCommit<'_> {
    pub fn sync(self) -> io::Result<()> {
        self.published.map_or(Ok(()), PublishedWrite::sync)
    }
}

/// Whether `name` is the file `of` of some Home Manager user.
fn is_home_file(name: &str, of: &str) -> bool {
    name.strip_prefix(HOME_FILE_PREFIX)
        .and_then(|rest| rest.strip_suffix(of))
        .is_some_and(|user| user.ends_with('-'))
}

#[cfg(test)]
mod tests;
