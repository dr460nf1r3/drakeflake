//! Which settings have to change, now or with other inputs, for the Upgrade Assistant page.

mod additions;

use std::path::Path;
use std::sync::Arc;

use additions::Compared;
pub use additions::NewOptions;
use drakeflake_evaluate::Cache;
use drakeflake_exec::CancelToken;
use drakeflake_flake::lock::{self, UpdatePlan};
use drakeflake_flake::{Fix, Nix, Notice, Problem, Target, upgrade_notices};
use tempfile::TempDir;

use super::editor::{Location, locate};
use super::preview::{lock_folder, newest_plan, read_local_lock};
use super::{Hub, PreviewError};

const LOCK_NAME: &str = "flake.lock";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    Current,
    Newest,
    NextRelease,
}

impl Basis {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "current" => Some(Self::Current),
            "newest" => Some(Self::Newest),
            "release" => Some(Self::NextRelease),
            _ => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::Newest => "newest",
            Self::NextRelease => "release",
        }
    }
}

#[derive(Debug)]
pub enum UpgradeMsg {
    Shown {
        target: Option<Target>,
        next_release: Option<String>,
    },
    Checked(Result<UpgradeReport, PreviewError>),
}

#[derive(Debug)]
pub struct UpgradeReport {
    pub basis: Basis,
    pub notices: Vec<(Notice, Vec<Location>)>,
    pub new_options: NewOptions,
}

/// Removes the lock again when dropped.
struct OtherLock {
    folder: TempDir,
    changed: bool,
}

impl OtherLock {
    fn write(nix: &Nix, target: &Target, basis: Basis) -> Result<Self, PreviewError> {
        let locked = read_local_lock(target)?;

        let plan = if basis == Basis::NextRelease {
            UpdatePlan::next_release(&locked)
        } else {
            newest_plan(nix, &locked)?
        };

        let folder = lock_folder(&std::env::temp_dir()).map_err(PreviewError::Folder)?;
        let changed = !plan.is_empty();

        if changed {
            lock::lock_into(nix, target, &plan, &folder.path().join(LOCK_NAME))
                .map_err(PreviewError::Flake)?;
        }

        Ok(Self { folder, changed })
    }
}

pub fn load(hub: &Arc<Hub>) {
    hub.spawn_background("upgrade", |hub, _| {
        let target = hub.target();
        let locked = target
            .as_ref()
            .and_then(|target| read_local_lock(target).ok());

        hub.mail.upgrade.post(UpgradeMsg::Shown {
            next_release: locked.and_then(|inputs| lock::next_release_of(&inputs)),
            target,
        });
    });
}

pub fn check(hub: &Arc<Hub>, basis: Basis) -> CancelToken {
    hub.spawn_cancellable("upgrade-check", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("upgrade-check", "Checking your settings…");

        let result = hub
            .target()
            .ok_or(PreviewError::NotLocal)
            .and_then(|target| report(nix, &target, &hub.caches().for_target(&target), basis))
            .inspect_err(|error| log::warn!("no upgrade check: {error}"));

        hub.mail.upgrade.post(UpgradeMsg::Checked(result));
    })
}

fn report(
    nix: &Nix,
    target: &Target,
    cache: &Cache,
    basis: Basis,
) -> Result<UpgradeReport, PreviewError> {
    let other = match basis {
        Basis::Current => None,
        Basis::Newest | Basis::NextRelease => Some(OtherLock::write(nix, target, basis)?),
    };

    let lock = other
        .as_ref()
        .filter(|other| other.changed)
        .map(|other| other.folder.path().join(LOCK_NAME));

    let compared = match &other {
        None => Compared::BeforeLastUpdate,
        Some(_) => Compared::OtherLock(lock.as_deref()),
    };

    let (notices, new_options) = std::thread::scope(|scope| {
        let new_options = scope.spawn(|| additions::read(nix, target, cache, compared));
        let notices = upgrade_notices(nix, target, lock.as_deref());

        (
            notices,
            new_options
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
        )
    });

    let notices = notices.map_err(PreviewError::Flake)?;
    let dir = target.local_dir();

    Ok(UpgradeReport {
        basis,
        new_options: without_replacements(new_options, &notices),
        notices: notices
            .into_iter()
            .map(|notice| {
                let places = places(&notice, dir.as_deref());
                (notice, places)
            })
            .collect(),
    })
}

/// The page already lists the new name of an option as what to change.
fn without_replacements(new_options: NewOptions, notices: &[Notice]) -> NewOptions {
    let NewOptions::Found(mut found) = new_options else {
        return new_options;
    };

    found.retain(|addition| {
        !notices.iter().any(|notice| match &notice.problem {
            Problem::Option {
                fix: Fix::Rename(to) | Fix::Rewrite(to),
                name: _,
                files: _,
            } => *to == addition.name,
            Problem::Option {
                fix: Fix::Remove | Fix::Unknown,
                name: _,
                files: _,
            }
            | Problem::Other => false,
        })
    });

    NewOptions::Found(found)
}

fn places(notice: &Notice, dir: Option<&Path>) -> Vec<Location> {
    match &notice.problem {
        Problem::Option {
            name,
            files,
            fix: _,
        } => locate(name, files, dir),
        Problem::Other => Vec::new(),
    }
}

#[cfg(test)]
mod tests;
