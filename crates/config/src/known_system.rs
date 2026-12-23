//! The system the user knows about, so the tray reports only a change made outside the app.

use std::io;
use std::path::{Path, PathBuf};

use drakeflake_fs::DirsError;

use crate::tray::lock_held;

const RUNNING: &str = "/run/current-system";
const NEXT_BOOT: &str = "/nix/var/nix/profiles/system";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Systems {
    running: Option<PathBuf>,
    /// A restart runs it, and that is no news after a "boot" of the app.
    next_boot: Option<PathBuf>,
}

impl Systems {
    #[must_use = "only reads two links"]
    pub fn read() -> Self {
        let system = |link: &str| Path::new(link).canonicalize().ok();

        Self {
            running: system(RUNNING),
            next_boot: system(NEXT_BOOT),
        }
    }

    pub fn remember(&self) {
        let saved = known_path()
            .map_err(io::Error::other)
            .and_then(|file| self.remember_in(&file));

        if let Err(error) = saved {
            log::warn!("the tray may report the running system: {error}");
        }
    }

    /// `false` before the app recorded a system for the first time.
    #[must_use = "only compares the running system"]
    pub fn is_news(&self) -> bool {
        known_path().is_ok_and(|file| self.is_news_to(&file))
    }

    fn remember_in(&self, file: &Path) -> io::Result<()> {
        let lines: Vec<_> = [&self.running, &self.next_boot]
            .into_iter()
            .flatten()
            .map(|system| system.to_string_lossy())
            .collect();

        drakeflake_fs::atomic_write(file, &lines.join("\n"))
    }

    fn is_news_to(&self, file: &Path) -> bool {
        let Some(running) = &self.running else {
            return false;
        };

        std::fs::read_to_string(file)
            .is_ok_and(|known| !known.lines().any(|system| Path::new(system) == running))
    }
}

fn known_path() -> Result<PathBuf, DirsError> {
    Ok(drakeflake_fs::state_dir()?.join("known-system"))
}

/// The app holds this lock during an operation, which may switch the system before it is remembered.
pub fn app_busy_path() -> Result<PathBuf, DirsError> {
    Ok(drakeflake_fs::runtime_dir()?.join("drakeflake-app-busy.lock"))
}

#[must_use = "probing the lock has no other effect"]
pub fn app_busy() -> bool {
    app_busy_path().is_ok_and(|path| lock_held(&path))
}

#[cfg(test)]
mod tests;
