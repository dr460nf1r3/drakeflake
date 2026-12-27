mod fallback;

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use drakeflake_closure::{DevShells, Reach, Retention, SYSTEM_PROFILE, generations_of};
use drakeflake_flake::SystemKind;
pub(super) use fallback::delete_command;
use serde::ser::SerializeStruct as _;
use serde::{Serialize, Serializer};

use super::argv::{arg, echo};
use super::listing::{list, readable};
use super::operations::{Exclusive, Operation, Outcome};
use super::programs::NIX_STORE;
use super::rebuild::console_elevation;
use super::system::{NhElevation, probe_nh};
use super::{GenerationsMsg, Hub, HubError, find_program, generations};

#[derive(Debug)]
pub struct Usage {
    pub space: Option<StoreSpace>,
    pub generations: usize,
    pub tried: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CleanupRequest {
    pub retention: Retention,
    pub shells: DevShells,
    pub optimise: Optimise,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreSpace {
    pub total: u64,
    pub free: u64,
}

/// QML reads an unknown size as 0 bytes.
impl Serialize for Usage {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let space = self.space.unwrap_or(StoreSpace { total: 0, free: 0 });
        let mut usage = serializer.serialize_struct("Usage", 4)?;
        usage.serialize_field("total", &space.total)?;
        usage.serialize_field("free", &space.free)?;
        usage.serialize_field("generations", &self.generations)?;
        usage.serialize_field("tried", &self.tried)?;
        usage.end()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Optimise {
    Run,
    Skip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Confirm {
    Ask,
    Skip,
}

impl Exclusive {
    fn clean(&self, request: CleanupRequest, kind: SystemKind) -> Outcome {
        if kind == SystemKind::Home {
            return self.clean_home(request.retention);
        }

        let elevation = console_elevation(self.console());

        let Some(nh) = find_program("nh") else {
            let Some(elevation) = elevation else {
                self.console()
                    .error("Cleaning up needs nh, or a way to get root (pkexec, run0 or sudo).");
                return Outcome::Failed;
            };

            return self.clean_without_nh(&elevation, request.retention);
        };

        let program = elevation.as_ref().map(drakeflake_file::Elevation::program);

        let confirm = if matches!(elevation, Some(drakeflake_file::Elevation::MacDialog(_))) {
            Confirm::Skip
        } else {
            Confirm::Ask
        };

        let elevation_args = NhElevation {
            program,
            features: probe_nh(self.nix().context(), &nh, &["clean", "all", "--help"]),
        };

        let system = Path::new(SYSTEM_PROFILE);
        let retention =
            request
                .retention
                .sparing(system, &generations_of(system), &in_use(system), now());

        if retention != request.retention {
            self.console().log(format!(
                "The newest {} generations stay, so that the running and the booted one do.",
                retention.keep
            ));
        }

        let args = clean_args(
            CleanupRequest {
                retention,
                ..request
            },
            elevation_args,
            confirm,
        );

        self.console().log(echo(OsStr::new("nh"), &args));
        self.in_work_dir(|dir| self.stream_pty(nh.as_os_str(), &args, dir))
    }
}

pub fn clean_up(hub: &Arc<Hub>, request: CleanupRequest) -> Result<(), HubError> {
    let kind = hub.capabilities().kind;

    hub.spawn_exclusive(Operation::Cleanup, move |run| {
        let outcome = run.clean(request, kind);
        run.mail().generations.post(GenerationsMsg::StoreChanged);
        ended(outcome, run.is_cancelled())
    })
}

// nh exits with 0 when a cancel interrupts the garbage collection.
const fn ended(outcome: Outcome, cancelled: bool) -> Outcome {
    match outcome {
        Outcome::Succeeded if cancelled => Outcome::Cancelled,
        Outcome::Succeeded | Outcome::Failed | Outcome::Cancelled => outcome,
    }
}

/// What a cleanup on this machine can remove.
pub(super) fn reach(kind: SystemKind) -> Reach {
    if kind == SystemKind::Home {
        return own_reach();
    }

    let system = Path::new(SYSTEM_PROFILE);
    let spared = in_use(system);

    if find_program("nh").is_some() {
        return Reach::Nh { spared };
    }

    Reach::Profiles {
        profiles: core::iter::once(system.to_owned())
            .chain(own_profiles())
            .collect(),
        spared,
    }
}

fn in_use(system: &Path) -> Vec<String> {
    generations::list_generations(system)
        .into_iter()
        .filter(|generation| generation.running || generation.booted)
        .map(|generation| generation.path.to_string_lossy().into_owned())
        .collect()
}

fn own_reach() -> Reach {
    Reach::Profiles {
        profiles: own_profiles(),
        spared: Vec::new(),
    }
}

fn own_profiles() -> Vec<PathBuf> {
    std::env::home_dir().map_or_else(Vec::new, |home| {
        let user = std::env::var("USER").ok();
        drakeflake_closure::own_profiles(&home, user.as_deref())
    })
}

/// Seconds since the epoch.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |age| age.as_secs())
}

#[must_use = "only measures the store, nothing is cleaned"]
pub(super) fn usage(kind: SystemKind) -> Usage {
    usage_in(tried_dir().as_deref(), kind)
}

pub(super) fn space_at(folder: &str) -> Option<StoreSpace> {
    rustix::fs::statvfs(folder)
        .inspect_err(|err| log::warn!("cannot read the size of {folder}: {err}"))
        .ok()
        .map(|stats| StoreSpace {
            total: stats.f_blocks.saturating_mul(stats.f_frsize),
            free: stats.f_bavail.saturating_mul(stats.f_frsize),
        })
}

fn usage_in(tried: Option<&Path>, kind: SystemKind) -> Usage {
    Usage {
        space: space_at(NIX_STORE),
        generations: generations::list_for(kind).len(),
        tried: tried.and_then(list).map_or(0, Iterator::count),
    }
}

pub(super) fn tried_dir() -> Option<PathBuf> {
    drakeflake_fs::cache_dir()
        .inspect_err(|err| log::warn!("no cache folder for tried packages: {err}"))
        .ok()
        .map(|root| root.join("try"))
}

#[must_use = "the number of removed links is what the user is told"]
pub fn remove_tried() -> usize {
    tried_dir().map_or(0, |dir| remove_links(&dir))
}

fn remove_links(dir: &Path) -> usize {
    let Some(entries) = list(dir) else {
        return 0;
    };

    let removed = readable(entries, dir)
        .filter(|entry| {
            let path = entry.path();
            std::fs::remove_file(&path)
                .inspect_err(|err| log::warn!("cannot remove {}: {err}", path.display()))
                .is_ok()
        })
        .count();

    log::info!("removed {removed} tried packages");
    removed
}

fn clean_args(
    CleanupRequest {
        retention: Retention { keep, days },
        shells,
        optimise,
    }: CleanupRequest,
    elevation: NhElevation<'_>,
    confirm: Confirm,
) -> Vec<OsString> {
    let mut args = vec![
        arg("clean"),
        arg("all"),
        arg("--keep"),
        arg(keep.max(1).to_string()),
        arg("--keep-since"),
        arg(format!("{days}d")),
    ];

    if confirm == Confirm::Ask {
        args.push(arg("--ask"));
    }

    if optimise == Optimise::Run {
        args.push(arg("--optimise"));
    }

    if shells == DevShells::Keep {
        // An nh without the narrower option can only leave build results alone as well.
        args.push(arg(if elevation.features.no_direnv {
            "--no-direnv"
        } else {
            "--no-gcroots"
        }));
    }

    args.extend(elevation.args());

    args
}

#[cfg(test)]
mod tests;
