//! The lock that tells the tray a deploy, roll back or install changes nodes right now.

use core::time::Duration;
use std::fs::{File, TryLockError};
use std::path::Path;

const TRIES: u32 = 20;
/// The tray's probe holds a shared lock for a moment only.
const RETRY_AFTER: Duration = Duration::from_millis(50);

/// Held until dropped. Without it the operation still runs, and only the tray may notify meanwhile.
#[derive(Debug)]
pub struct FleetBusy {
    _file: File,
}

impl FleetBusy {
    /// Test hubs must not lock a file in the user's runtime dir.
    #[cfg(test)]
    pub const fn hold() -> Option<Self> {
        None
    }

    #[cfg(not(test))]
    #[must_use = "the lock is released when the guard is dropped"]
    pub fn hold() -> Option<Self> {
        let path = drakeflake_config::fleet_busy_path()
            .inspect_err(|error| log::warn!("no runtime dir for the fleet lock: {error}"))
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

#[cfg(test)]
mod tests;
