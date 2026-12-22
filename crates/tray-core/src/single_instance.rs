//! One tray per user session: two would notify twice.

use core::fmt;
use core::time::Duration;
use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use drakeflake_fs::DirsError;

/// The app probes the lock with a shared lock at launch, when the autostarted tray starts too.
const PATIENCE: Duration = Duration::from_secs(1);
const RETRY_EVERY: Duration = Duration::from_millis(50);

#[derive(Debug)]
pub enum NotStarted {
    AlreadyRunning,
    Dirs(DirsError),
    NoLock {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
}

impl fmt::Display for NotStarted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyRunning => f.write_str("already running"),
            Self::Dirs(error) => write!(f, "not starting: {error}"),
            Self::NoLock {
                action,
                path,
                source,
            } => write!(
                f,
                "not starting: cannot {action} {}: {source}",
                path.display()
            ),
        }
    }
}

/// The message already holds the direct cause, because each tray prints it alone.
impl core::error::Error for NotStarted {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::AlreadyRunning => None,
            Self::Dirs(error) => error.source(),
            Self::NoLock {
                action: _,
                path: _,
                source,
            } => source.source(),
        }
    }
}

impl NotStarted {
    /// A second tray is not a failure, an unguarded one is.
    #[must_use = "only maps the refusal to a code"]
    pub const fn exit_code(&self) -> i32 {
        match self {
            Self::AlreadyRunning => 0,
            Self::Dirs(_)
            | Self::NoLock {
                action: _,
                path: _,
                source: _,
            } => 1,
        }
    }

    fn no_lock(action: &'static str, path: &Path) -> impl FnOnce(io::Error) -> Self {
        move |source| Self::NoLock {
            action,
            path: path.to_owned(),
            source,
        }
    }
}

/// Dropping the file releases the tray lock. Runs before the log opens, so the caller reports a refusal.
pub fn single_instance() -> Result<File, NotStarted> {
    let path = drakeflake_config::tray_lock_path().map_err(NotStarted::Dirs)?;

    claim(&path, PATIENCE)
}

fn claim(path: &Path, patience: Duration) -> Result<File, NotStarted> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(NotStarted::no_lock("create", dir))?;
    }

    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(NotStarted::no_lock("open", path))?;

    let deadline = Instant::now() + patience;

    loop {
        match file.try_lock() {
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(RETRY_EVERY);
            }
            other => return locked(other, file, path),
        }
    }
}

fn locked(attempt: Result<(), TryLockError>, file: File, path: &Path) -> Result<File, NotStarted> {
    match attempt {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(NotStarted::AlreadyRunning),
        Err(TryLockError::Error(error)) => Err(NotStarted::no_lock("lock", path)(error)),
    }
}

#[cfg(test)]
mod tests;
