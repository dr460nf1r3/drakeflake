mod fallback;

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::ser::SerializeStruct as _;
use serde::{Serialize, Serializer};

use super::argv::{arg, echo};
use super::listing::{list, readable};
use super::operations::{Exclusive, Outcome, Reporting};
use super::programs::NIX_STORE;
use super::rebuild::console_elevation;
use super::system::{NhElevation, probe_nh};
use super::{Hub, HubError, find_program, generations};

#[derive(Debug)]
pub struct Usage {
    pub space: Option<StoreSpace>,
    pub generations: usize,
    pub tried: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retention {
    pub keep: u32,
    pub days: u32,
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
    fn clean(&self, retention: Retention, optimise: Optimise) -> Outcome {
        let elevation = console_elevation(self.console());

        let Some(nh) = find_program("nh") else {
            let Some(elevation) = elevation else {
                self.console()
                    .error("Cleaning up needs nh, or a way to get root (pkexec, run0 or sudo).");
                return Outcome::Failed;
            };

            return self.clean_without_nh(&elevation, retention);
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

        let args = clean_args(retention, optimise, elevation_args, confirm);
        self.console().log(echo(OsStr::new("nh"), &args));
        self.in_work_dir(|dir| self.stream_pty(nh.as_os_str(), &args, dir))
    }
}

pub fn clean_up(hub: &Arc<Hub>, retention: Retention, optimise: Optimise) -> Result<(), HubError> {
    hub.spawn_exclusive("cleanup", Reporting::Shown, move |run| {
        run.clean(retention, optimise)
    })
}

#[must_use = "only measures the store, nothing is cleaned"]
pub fn usage() -> Usage {
    usage_in(tried_dir().as_deref())
}

fn usage_in(tried: Option<&Path>) -> Usage {
    let space = rustix::fs::statvfs(NIX_STORE)
        .inspect_err(|err| log::warn!("cannot read the size of /nix/store: {err}"))
        .ok()
        .map(|stats| StoreSpace {
            total: stats.f_blocks.saturating_mul(stats.f_frsize),
            free: stats.f_bavail.saturating_mul(stats.f_frsize),
        });

    Usage {
        space,
        generations: generations::list_generations(Path::new(generations::PROFILES)).len(),
        tried: tried.and_then(list).map_or(0, Iterator::count),
    }
}

fn tried_dir() -> Option<PathBuf> {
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
    Retention { keep, days }: Retention,
    optimise: Optimise,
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

    args.extend(elevation.args());

    args
}

#[cfg(test)]
mod tests;
