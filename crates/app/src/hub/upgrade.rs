//! Which settings have to change, now or with other inputs, for the Upgrade Assistant page.

use std::path::Path;
use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_flake::lock::{self, UpdatePlan};
use drakeflake_flake::{Nix, Notice, Problem, Target, upgrade_notices};

use super::editor::{Location, locate};
use super::preview::{lock_folder, newest_plan, read_local_lock};
use super::{Hub, PreviewError};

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
            .and_then(|target| report(nix, &target, basis))
            .inspect_err(|error| log::warn!("no upgrade check: {error}"));

        hub.mail.upgrade.post(UpgradeMsg::Checked(result));
    })
}

fn report(nix: &Nix, target: &Target, basis: Basis) -> Result<UpgradeReport, PreviewError> {
    let notices = match basis {
        Basis::Current => upgrade_notices(nix, target, None).map_err(PreviewError::Flake)?,
        Basis::Newest | Basis::NextRelease => with_other_inputs(nix, target, basis)?,
    };

    let dir = target.local_dir();

    Ok(UpgradeReport {
        notices: notices
            .into_iter()
            .map(|notice| {
                let places = places(&notice, dir.as_deref());
                (notice, places)
            })
            .collect(),
        basis,
    })
}

fn with_other_inputs(
    nix: &Nix,
    target: &Target,
    basis: Basis,
) -> Result<Vec<Notice>, PreviewError> {
    let locked = read_local_lock(target)?;

    let plan = if basis == Basis::NextRelease {
        UpdatePlan::next_release(&locked)
    } else {
        newest_plan(nix, &locked)?
    };

    let folder = lock_folder(&std::env::temp_dir()).map_err(PreviewError::Folder)?;
    let file = folder.path().join("flake.lock");
    let new_lock = (!plan.is_empty()).then_some(file.as_path());

    if let Some(new_lock) = new_lock {
        lock::lock_into(nix, target, &plan, new_lock).map_err(PreviewError::Flake)?;
    }

    upgrade_notices(nix, target, new_lock).map_err(PreviewError::Flake)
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
