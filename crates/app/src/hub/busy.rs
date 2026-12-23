//! Locks that tell the tray to stay quiet about what the app changes right now.

use core::time::Duration;
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};

use drakeflake_config::Systems;
use drakeflake_fs::DirsError;

const TRIES: u32 = 20;
/// The tray's probe holds a shared lock for a moment only.
const RETRY_AFTER: Duration = Duration::from_millis(50);

/// Held until dropped. Without it the operation still runs, and only the tray may notify meanwhile.
#[derive(Debug)]
pub struct Busy {
    _file: File,
}

impl Busy {
    /// While a deploy, roll back or install changes nodes.
    #[must_use = "the lock is released when the guard is dropped"]
    pub fn with_fleet() -> Option<Self> {
        Self::hold(drakeflake_config::fleet_busy_path)
    }

    fn hold(path: impl FnOnce() -> Result<PathBuf, DirsError>) -> Option<Self> {
        // Test hubs must not lock a file in the user's runtime dir.
        if cfg!(test) {
            return None;
        }

        let path = path()
            .inspect_err(|error| log::warn!("no runtime dir for a lock: {error}"))
            .ok()?;

        Self::hold_at(&path)
    }

    #[must_use = "the lock is released when the guard is dropped"]
    pub fn hold_at(path: &Path) -> Option<Self> {
        let file = File::create(path)
            .inspect_err(|error| log::warn!("cannot open {}: {error}", path.display()))
            .ok()?;

        for _ in 0..TRIES {
            match file.try_lock() {
                Ok(()) => return Some(Self { _file: file }),
                Err(TryLockError::WouldBlock) => std::thread::sleep(RETRY_AFTER),
                Err(TryLockError::Error(error)) => {
                    log::warn!("cannot lock {}: {error}", path.display());
                    return None;
                }
            }
        }

        log::debug!("{} stays locked by another app", path.display());
        None
    }
}

/// Runs `job`, and remembers the system it switched to as a change of this app.
pub fn as_own_change<T>(job: impl FnOnce() -> T) -> T {
    let _busy = Busy::hold(drakeflake_config::app_busy_path);
    let before = Systems::read();
    let done = job();
    let after = Systems::read();

    if after != before {
        remember(&after);
    }

    done
}

/// Called when the user sees the generations, too.
pub fn remember(systems: &Systems) {
    if !cfg!(test) {
        systems.remember();
    }
}

#[cfg(test)]
mod tests;
