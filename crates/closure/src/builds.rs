//! What this machine compiled itself, and how long that took.

use core::cmp::Reverse;
use core::time::Duration;
use std::collections::{BTreeMap, HashMap};
use std::fs::Metadata;
use std::path::Path;
use std::time::SystemTime;

use crate::graph::{Closure, Package, Reasons};
use crate::name::StoreName;

/// Nix creates one file here when it starts a build and closes it at the end.
pub const BUILD_LOGS: &str = "/nix/var/log/nix/drvs";
/// Units, files in `/etc` and wrappers are built on every machine, nearly all in less than a second.
const LONG: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    pub path: String,
    pub deriver: String,
    pub name: StoreName,
    /// Unknown without a log, or on a file system that keeps no birth times.
    pub took: Option<Duration>,
    pub has_log: bool,
    pub reasons: Option<Reasons>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Builds {
    /// The longest first, those without a time last.
    pub long: Vec<Build>,
    pub short: usize,
    pub short_total: Duration,
    /// Builds without a time that have no version either, such as units.
    pub untimed: usize,
}

/// How long the packages of a system took, by name.
#[derive(Debug, Default)]
pub struct LastBuilds(HashMap<(String, String), (SystemTime, Duration)>);

struct Found<'a> {
    deriver: &'a str,
    package: &'a Package,
    log: Option<Metadata>,
}

impl Builds {
    /// `logs` is [`BUILD_LOGS`].
    #[must_use = "only reads the logs"]
    pub fn of(closure: &Closure, logs: &Path) -> Self {
        let mut builds = Self::default();

        for found in found(closure, logs) {
            let name = found.name();

            match found.took() {
                Some(took) if took < LONG => {
                    builds.short += 1;
                    builds.short_total += took;
                }
                None if !name.is_versioned() => builds.untimed += 1,
                took => builds.long.push(Build {
                    path: found.package.path.clone(),
                    deriver: found.deriver.to_owned(),
                    took,
                    has_log: found.log.is_some(),
                    reasons: closure.reasons(&found.package.path, 1),
                    name,
                }),
            }
        }

        builds.long.sort_by_key(|build| Reverse(build.took));
        builds
    }

    #[must_use = "only adds up the times"]
    pub fn total(&self) -> Duration {
        let long: Duration = self.long.iter().filter_map(|build| build.took).sum();

        long + self.short_total
    }
}

impl LastBuilds {
    /// `logs` is [`BUILD_LOGS`].
    #[must_use = "only reads the logs"]
    pub fn of(closure: &Closure, logs: &Path) -> Self {
        let mut last: HashMap<_, (SystemTime, Duration)> = HashMap::new();

        for found in found(closure, logs) {
            let ended = found.log.as_ref().and_then(|log| log.modified().ok());

            if let (Some(ended), Some(took)) = (ended, found.took()) {
                let known = last.entry(key(&found.name())).or_insert((ended, took));

                if known.0 < ended {
                    *known = (ended, took);
                }
            }
        }

        Self(last)
    }

    #[must_use = "only looks up the time"]
    pub fn took(&self, name: &StoreName) -> Option<Duration> {
        self.0.get(&key(name)).map(|(_, took)| *took)
    }
}

impl Found<'_> {
    fn name(&self) -> StoreName {
        StoreName::of(self.deriver.trim_end_matches(".drv"))
    }

    fn took(&self) -> Option<Duration> {
        let log = self.log.as_ref()?;

        log.modified()
            .ok()?
            .duration_since(log.created().ok()?)
            .ok()
    }
}

/// `logs` is [`BUILD_LOGS`].
#[must_use = "only looks for the log"]
pub fn has_log(package: &Package, logs: &Path) -> bool {
    package
        .built_by
        .as_ref()
        .is_some_and(|deriver| log_of(deriver, logs).is_some())
}

/// `firefox-146.0_fish-completions` is another build than `firefox-146.0`.
fn key(name: &StoreName) -> (String, String) {
    let part = name
        .version
        .strip_prefix(name.release())
        .unwrap_or_default();

    (name.name.clone(), part.to_owned())
}

/// One entry for each derivation, with its main output if that is there.
fn found<'a>(closure: &'a Closure, logs: &Path) -> Vec<Found<'a>> {
    let mut packages: BTreeMap<&str, &Package> = BTreeMap::new();

    for package in closure.packages() {
        if let Some(deriver) = &package.built_by {
            let known = packages.entry(deriver).or_insert(package);

            if package.name.output.is_empty() {
                *known = package;
            }
        }
    }

    packages
        .into_iter()
        .map(|(deriver, package)| Found {
            deriver,
            package,
            log: log_of(deriver, logs),
        })
        .collect()
}

fn log_of(deriver: &str, logs: &Path) -> Option<Metadata> {
    let (folder, file) = deriver.rsplit('/').next()?.split_at_checked(2)?;
    let folder = logs.join(folder);

    folder
        .join(format!("{file}.bz2"))
        .metadata()
        .or_else(|_| folder.join(file).metadata())
        .ok()
}

#[cfg(test)]
mod tests;
