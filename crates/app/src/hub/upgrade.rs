//! Which settings have to change, now or with other inputs, for the Upgrade Assistant page.

mod additions;

use std::path::Path;
use std::sync::Arc;

use additions::Compared;
pub use additions::NewOptions;
use drakeflake_evaluate::{Cache, OtherLock, UpgradeRecord, UpgradeRecordFile, read_local_lock};
use drakeflake_exec::CancelToken;
use drakeflake_flake::{Fix, Nix, Notice, Problem, Target, lock, upgrade_notices};

use super::editor::{Location, locate};
use super::fleet::now;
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
    /// Another flake or host is loading.
    Reset,
    Shown {
        target: Option<Target>,
        next_release: Option<String>,
    },
    Checked(Result<UpgradeReport, PreviewError>),
    /// Files of the user changed.
    Outdated,
}

#[derive(Debug)]
pub struct UpgradeReport {
    pub basis: Basis,
    pub notices: Vec<(Notice, Vec<Location>)>,
    pub new_options: NewOptions,
}

pub fn load(hub: &Arc<Hub>) {
    let epoch = hub.session().target_epoch();

    hub.spawn_background("upgrade", move |hub, _| {
        let target = hub.target();
        let locked = target
            .as_ref()
            .and_then(|target| read_local_lock(target).ok());

        hub.post_about_target(epoch, |mail| {
            mail.upgrade.post(UpgradeMsg::Shown {
                next_release: locked.and_then(|inputs| lock::next_release_of(&inputs)),
                target,
            });
        });
    });
}

pub fn check(hub: &Arc<Hub>, basis: Basis) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("upgrade-check", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("upgrade-check", "Checking your settings…");

        let result = hub
            .target()
            .ok_or(PreviewError::NotLocal)
            .and_then(|target| {
                let report = report(nix, &target, &hub.caches().for_target(&target), basis)?;

                if basis == Basis::Newest {
                    tell_tray(&target, &report);
                }

                Ok(report)
            })
            .inspect_err(|error| log::warn!("no upgrade check: {error}"));

        hub.post_about_target(epoch, |mail| mail.upgrade.post(UpgradeMsg::Checked(result)));
    })
}

fn tell_tray(target: &Target, report: &UpgradeReport) {
    let Some(dir) = target.local_dir() else {
        return;
    };

    let notices = report.notices.iter().map(|(notice, _)| notice);
    let record = UpgradeRecord::new(notices, now());

    let saved = UpgradeRecordFile::of(&dir, target.host.as_str())
        .map_err(std::io::Error::other)
        .and_then(|file| file.save(&record));

    if let Err(error) = saved {
        log::warn!("the tray does not see this check: {error}");
    }
}

fn report(
    nix: &Nix,
    target: &Target,
    cache: &Cache,
    basis: Basis,
) -> Result<UpgradeReport, PreviewError> {
    let other = match basis {
        Basis::Current => None,
        Basis::Newest => Some(OtherLock::newest(nix, target)?),
        Basis::NextRelease => Some(OtherLock::next_release(nix, target)?),
    };

    let lock = other.as_ref().and_then(OtherLock::file);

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
