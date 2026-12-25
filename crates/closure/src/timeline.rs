use core::time::Duration;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::PathBuf;

use drakeflake_exec::{Context, Invocation};

use crate::error::ClosureError;
use crate::name::StoreName;
use crate::read::checked;

const TIMEOUT: Duration = Duration::from_mins(1);

type Versions = BTreeSet<String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct System {
    /// The number of the generation.
    pub id: u32,
    pub date: Option<u64>,
    pub path: PathBuf,
}

/// A generation with other versions of a package than the one before.
#[derive(Debug, PartialEq, Eq)]
pub struct Step {
    pub id: u32,
    pub date: Option<u64>,
    /// Empty when the package is new.
    pub before: Versions,
    /// Empty when the package is gone.
    pub after: Versions,
    /// Nothing is known about the time before the oldest generation.
    pub oldest: bool,
}

/// When each package changed, over all generations.
#[derive(Debug, Default)]
pub struct Timeline {
    packages: BTreeMap<String, Vec<Step>>,
}

impl Timeline {
    pub fn read(exec: &Context, mut systems: Vec<System>) -> Result<Self, ClosureError> {
        systems.sort_unstable_by_key(|system| system.id);

        let mut packages: BTreeMap<String, Vec<Step>> = BTreeMap::new();
        let mut before: BTreeMap<String, Versions> = BTreeMap::new();

        for (at, system) in systems.iter().enumerate() {
            let after = versions(exec, system)?;
            let names: BTreeSet<&String> = before.keys().chain(after.keys()).collect();

            for name in names {
                let old = before.get(name);
                let new = after.get(name);

                if old != new {
                    packages.entry(name.clone()).or_default().push(Step {
                        id: system.id,
                        date: system.date,
                        before: old.cloned().unwrap_or_default(),
                        after: new.cloned().unwrap_or_default(),
                        oldest: at == 0,
                    });
                }
            }

            before = after;
        }

        Ok(Self { packages })
    }

    /// Packages whose name holds every word, the exact name first. The steps go from old to new.
    pub fn find(&self, query: &str) -> Vec<(&str, &[Step])> {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();

        if words.is_empty() {
            return Vec::new();
        }

        let mut found: Vec<(&str, &[Step])> = self
            .packages
            .iter()
            .filter(|(name, _)| {
                let name = name.to_lowercase();
                words.iter().all(|word| name.contains(word))
            })
            .map(|(name, steps)| (name.as_str(), steps.as_slice()))
            .collect();

        found.sort_by_key(|(name, _)| (!name.eq_ignore_ascii_case(query.trim()), name.len()));
        found
    }
}

/// The system also holds paths such as `unit-systemd-fsck-.service` and `etc-systemd-user-preset-00`.
pub fn is_package(name: &StoreName) -> bool {
    name.version
        .starts_with(|first: char| first.is_ascii_digit())
        && !["unit-", "etc-"]
            .iter()
            .any(|prefix| name.name.starts_with(prefix))
}

fn versions(exec: &Context, system: &System) -> Result<BTreeMap<String, Versions>, ClosureError> {
    let args = [
        OsStr::new("--query"),
        OsStr::new("--requisites"),
        system.path.as_os_str(),
    ];

    let answer = checked(exec.run(Invocation::new("nix-store", args, TIMEOUT))?)?;
    let mut found: BTreeMap<String, Versions> = BTreeMap::new();

    for path in answer.stdout().lines() {
        let name = StoreName::of(path);

        if is_package(&name) {
            let release = name.release().to_owned();
            found.entry(name.name).or_default().insert(release);
        }
    }

    Ok(found)
}

#[cfg(test)]
mod tests;
