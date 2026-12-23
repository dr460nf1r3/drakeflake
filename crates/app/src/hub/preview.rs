//! What updating every input would bring, without changing the flake.

use core::fmt;
use std::path::Path;
use std::sync::Arc;

use drakeflake_closure::{Change, Upcoming};
use drakeflake_flake::lock::{self, Inputs, LockedInput, UpdateCheck, UpdatePlan};
use drakeflake_flake::{FlakeError, LockError, Nix, SystemKind, Target};
use tempfile::TempDir;

use super::{Hub, InputsMsg};

#[derive(Debug)]
pub struct UpdatePreview {
    pub moved: Vec<Moved>,
    pub upcoming: Upcoming,
    /// Unknown for a host that is not this machine.
    pub changes: Option<Vec<Change>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Moved {
    pub input: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug)]
pub enum PreviewError {
    NotLocal,
    Cancelled,
    Folder(std::io::Error),
    Lock(LockError),
    Flake(FlakeError),
}

impl PreviewError {
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::Cancelled => true,
            Self::Flake(error) => error.is_cancelled(),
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
            Self::Flake(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for PreviewError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NotLocal | Self::Cancelled => None,
            Self::Folder(error) => Some(error),
            Self::Lock(error) => Some(error),
            Self::Flake(error) => Some(error),
        }
    }
}

pub fn start(hub: &Arc<Hub>) {
    hub.spawn_background("update-preview", |hub, nix| {
        let _activity = hub
            .console()
            .activity("update-preview", "Previewing the update…");

        let result = hub
            .target()
            .ok_or(PreviewError::NotLocal)
            .and_then(|target| preview(nix, &target))
            .inspect_err(|error| log::warn!("no update preview: {error}"));

        hub.mail.inputs.post(InputsMsg::Preview(result));
    });
}

fn preview(nix: &Nix, target: &Target) -> Result<UpdatePreview, PreviewError> {
    let locked = read_local_lock(target)?;
    let plan = newest_plan(nix, &locked)?;
    let folder = lock_folder(&std::env::temp_dir()).map_err(PreviewError::Folder)?;
    let file = folder.path().join("flake.lock");
    let new_lock = (!plan.is_empty()).then_some(file.as_path());

    let moved = if let Some(new_lock) = new_lock {
        lock::lock_into(nix, target, &plan, new_lock).map_err(PreviewError::Flake)?;
        let after = lock::read_lock(folder.path()).map_err(PreviewError::Lock)?;

        moved_inputs(&locked, &after)
    } else {
        Vec::new()
    };

    let answer = lock::dry_run(nix, target, new_lock).map_err(PreviewError::Flake)?;
    let upcoming = Upcoming::parse(&answer);

    Ok(UpdatePreview {
        moved,
        changes: is_this_machine(nix, target)
            .then(|| changes(nix, &upcoming))
            .flatten(),
        upcoming,
    })
}

/// Nix refuses a lock file below a symlink, and the temporary folder of macOS is below one.
pub(super) fn lock_folder(parent: &Path) -> std::io::Result<TempDir> {
    tempfile::tempdir_in(parent.canonicalize()?)
}

pub(super) fn read_local_lock(target: &Target) -> Result<Vec<LockedInput>, PreviewError> {
    let dir = target.local_dir().ok_or(PreviewError::NotLocal)?;

    lock::read_lock(&dir).map_err(PreviewError::Lock)
}

pub(super) fn newest_plan(nix: &Nix, locked: &[LockedInput]) -> Result<UpdatePlan, PreviewError> {
    let checked = lock::check_updates(nix.context(), locked);

    if checked
        .iter()
        .any(|(_, check)| *check == UpdateCheck::Cancelled)
    {
        return Err(PreviewError::Cancelled);
    }

    Ok(UpdatePlan::new(&checked, Inputs::All))
}

fn moved_inputs(before: &[LockedInput], after: &[LockedInput]) -> Vec<Moved> {
    after
        .iter()
        .filter_map(|new| {
            let old = before.iter().find(|old| old.name == new.name)?;

            (old.locked_url != new.locked_url || old.rev != new.rev).then(|| Moved {
                input: new.name.clone(),
                from: old.rev.clone(),
                to: new.rev.clone(),
            })
        })
        .collect()
}

fn is_this_machine(nix: &Nix, target: &Target) -> bool {
    target.kind == SystemKind::native()
        && drakeflake_flake::local_hostname(nix.context()).as_deref() == Some(target.host.as_str())
}

fn changes(nix: &Nix, upcoming: &Upcoming) -> Option<Vec<Change>> {
    let roots = drakeflake_closure::roots(None);

    drakeflake_closure::read(nix.context(), &roots, None)
        .inspect_err(|error| log::warn!("no old versions for the preview: {error}"))
        .ok()
        .map(|running| upcoming.changes(&running))
}

#[cfg(test)]
mod tests;
