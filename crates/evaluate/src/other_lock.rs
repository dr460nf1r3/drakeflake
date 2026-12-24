//! Another `flake.lock` for a flake, in a folder of its own, so the flake stays as it is.

use core::fmt;
use std::path::{Path, PathBuf};

use drakeflake_flake::lock::{self, Inputs, LockedInput, UpdateCheck, UpdatePlan};
use drakeflake_flake::{FlakeError, LockError, Nix, Notice, Target, upgrade_notices};
use tempfile::TempDir;

const LOCK_NAME: &str = "flake.lock";

#[derive(Debug)]
pub enum PreviewError {
    NotLocal,
    Cancelled,
    Folder(std::io::Error),
    Lock(LockError),
    /// Nix could not lock the newer inputs, for example without a network.
    Relock(FlakeError),
    Flake(FlakeError),
}

impl PreviewError {
    #[must_use = "only reads the error"]
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::Cancelled => true,
            Self::Relock(error) | Self::Flake(error) => error.is_cancelled(),
            Self::NotLocal | Self::Folder(_) | Self::Lock(_) => false,
        }
    }
}

impl fmt::Display for PreviewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocal => f.write_str("This needs a local flake directory."),
            Self::Cancelled => f.write_str("The preview was cancelled."),
            Self::Folder(error) => write!(f, "Cannot create a temporary folder: {error}"),
            Self::Lock(error) => error.fmt(f),
            Self::Relock(error) | Self::Flake(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for PreviewError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NotLocal | Self::Cancelled => None,
            Self::Folder(error) => Some(error),
            Self::Lock(error) => Some(error),
            Self::Relock(error) | Self::Flake(error) => Some(error),
        }
    }
}

/// Removes the lock again when dropped.
#[derive(Debug)]
pub struct OtherLock {
    folder: TempDir,
    changed: bool,
}

impl OtherLock {
    /// Every input in its newest revision.
    pub fn newest(nix: &Nix, target: &Target) -> Result<Self, PreviewError> {
        let plan = newest_plan(nix, &read_local_lock(target)?)?;
        Self::write(nix, target, &plan)
    }

    pub fn next_release(nix: &Nix, target: &Target) -> Result<Self, PreviewError> {
        let plan = UpdatePlan::next_release(&read_local_lock(target)?);
        Self::write(nix, target, &plan)
    }

    pub fn write(nix: &Nix, target: &Target, plan: &UpdatePlan) -> Result<Self, PreviewError> {
        let folder = lock_folder(&std::env::temp_dir()).map_err(PreviewError::Folder)?;
        let changed = !plan.is_empty();

        if changed {
            lock::lock_into(nix, target, plan, &folder.path().join(LOCK_NAME))
                .map_err(PreviewError::Relock)?;
        }

        Ok(Self { folder, changed })
    }

    /// `None` when it would be the lock of the flake.
    #[must_use = "only names the file"]
    pub fn file(&self) -> Option<PathBuf> {
        self.changed.then(|| self.folder.path().join(LOCK_NAME))
    }

    #[must_use = "only names the folder"]
    pub fn folder(&self) -> &Path {
        self.folder.path()
    }
}

/// What the configuration has to change with the newest inputs.
pub fn newest_notices(nix: &Nix, target: &Target) -> Result<Vec<Notice>, PreviewError> {
    let newest = OtherLock::newest(nix, target)?;

    upgrade_notices(nix, target, newest.file().as_deref()).map_err(PreviewError::Flake)
}

pub fn read_local_lock(target: &Target) -> Result<Vec<LockedInput>, PreviewError> {
    let dir = target.local_dir().ok_or(PreviewError::NotLocal)?;

    lock::read_lock(&dir).map_err(PreviewError::Lock)
}

pub fn newest_plan(nix: &Nix, locked: &[LockedInput]) -> Result<UpdatePlan, PreviewError> {
    let checked = lock::check_updates(nix.context(), locked);

    if checked
        .iter()
        .any(|(_, check)| *check == UpdateCheck::Cancelled)
    {
        return Err(PreviewError::Cancelled);
    }

    Ok(UpdatePlan::new(&checked, Inputs::All))
}

/// Nix refuses a lock file below a symlink, and the temporary folder of macOS is below one.
fn lock_folder(parent: &Path) -> std::io::Result<TempDir> {
    tempfile::tempdir_in(parent.canonicalize()?)
}

#[cfg(test)]
mod tests;
