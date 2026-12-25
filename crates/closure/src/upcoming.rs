//! What a build would bring, from the answer of `nix build --dry-run`.

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::Closure;
use crate::name::StoreName;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Upcoming {
    pub built: Vec<StoreName>,
    /// The derivations of `built`, in the same order.
    pub derivations: Vec<String>,
    pub fetched: Vec<StoreName>,
    /// As Nix words them, for example `6.9 MiB`. Empty when nothing is fetched.
    pub download: String,
    pub unpacked: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub name: String,
    pub old: Vec<String>,
    pub new: Vec<String>,
    /// This machine has to build it.
    pub built: bool,
}

#[derive(Clone, Copy)]
enum List {
    Built,
    Fetched,
}

impl Upcoming {
    #[must_use = "only reads the answer"]
    pub fn parse(answer: &str) -> Self {
        let mut upcoming = Self::default();
        let mut list = None;

        for line in answer.lines() {
            if let Some(path) = line.strip_prefix("  /nix/store/") {
                let name = StoreName::of(path.trim_end().trim_end_matches(".drv"));

                match list {
                    Some(List::Built) => {
                        upcoming.built.push(name);
                        upcoming.derivations.push(line.trim().to_owned());
                    }
                    Some(List::Fetched) => upcoming.fetched.push(name),
                    None => {}
                }
            } else if line.contains(" will be built") {
                list = Some(List::Built);
            } else if line.contains(" will be fetched") {
                list = Some(List::Fetched);
                (upcoming.download, upcoming.unpacked) = sizes(line).unwrap_or_default();
            } else {
                list = None;
            }
        }

        upcoming
    }

    /// Room the downloads need. What this machine builds itself has no known size.
    #[must_use = "only reads the size"]
    pub fn unpacked_bytes(&self) -> Option<u64> {
        let (number, unit) = self.unpacked.split_once(' ')?;
        let (whole, tenth) = number.split_once('.').unwrap_or((number, "0"));
        let tenths = whole.parse::<u64>().ok()?.checked_mul(10)? + tenth.parse::<u64>().ok()?;

        let scale: u64 = match unit {
            "KiB" => 1 << 10_u32,
            "MiB" => 1 << 20_u32,
            "GiB" => 1 << 30_u32,
            "TiB" => 1 << 40_u32,
            _ => return None,
        };

        Some(tenths.checked_mul(scale)? / 10)
    }

    /// The packages of `running` that come in a version it does not have.
    #[must_use = "only compares"]
    pub fn changes(&self, running: &Closure) -> Vec<Change> {
        let mut old: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();

        for package in running.packages() {
            old.entry(&package.name.name)
                .or_default()
                .insert(package.name.release());
        }

        let mut new: BTreeMap<&str, (BTreeSet<&str>, bool)> = BTreeMap::new();
        let built = self.built.iter().map(|name| (name, true));
        let fetched = self.fetched.iter().map(|name| (name, false));

        for (name, is_built) in built.chain(fetched).filter(|(name, _)| name.is_versioned()) {
            let known = old
                .get(name.name.as_str())
                .is_none_or(|versions| versions.contains(name.release()));

            if !known {
                let entry = new.entry(&name.name).or_default();
                entry.0.insert(name.release());
                entry.1 |= is_built;
            }
        }

        let owned = |versions: &BTreeSet<&str>| {
            versions
                .iter()
                .filter(|version| !version.is_empty())
                .map(|version| (*version).to_owned())
                .collect()
        };

        new.into_iter()
            .map(|(name, (versions, is_built))| Change {
                name: name.to_owned(),
                old: old.get(name).map(owned).unwrap_or_default(),
                new: owned(&versions),
                built: is_built,
            })
            .collect()
    }
}

/// From `(6.9 MiB download, 47.8 MiB unpacked)`.
fn sizes(line: &str) -> Option<(String, String)> {
    let (_, sizes) = line.split_once('(')?;
    let (download, rest) = sizes.split_once(" download, ")?;
    let (unpacked, _) = rest.split_once(" unpacked")?;

    Some((download.to_owned(), unpacked.to_owned()))
}

#[cfg(test)]
mod tests;
