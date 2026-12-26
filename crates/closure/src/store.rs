//! Every path in the store and what keeps it alive, by the rules of Nix's garbage collector.

use core::time::Duration;
use std::collections::{BTreeMap, HashMap};
use std::ffi::OsStr;
use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use drakeflake_exec::{Context, Invocation};
use drakeflake_flake::NIX_FEATURES;
use serde::Deserialize;

use crate::error::ClosureError;
use crate::read::{checked, with_json_format};

const TIMEOUT: Duration = Duration::from_mins(2);
/// The outputs come first in a derivation file.
const OUTPUTS_HEAD: u64 = 16 * 1024;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Info<'a> {
    nar_size: u64,
    #[serde(borrow)]
    references: Vec<&'a str>,
    #[serde(borrow, default)]
    deriver: Option<&'a str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub outputs: bool,
    pub derivations: bool,
}

#[derive(Debug, Default)]
pub struct Store {
    ids: HashMap<String, usize>,
    sizes: Vec<u64>,
    keeps: Vec<Vec<usize>>,
}

impl Store {
    pub fn read(exec: &Context) -> Result<Self, ClosureError> {
        let settings = Settings::read(exec);
        let answer = with_json_format(|format| {
            let args = NIX_FEATURES
                .iter()
                .chain(&["path-info", "--all"])
                .chain(format);

            exec.run(Invocation::new("nix", args, TIMEOUT).failure(log::Level::Debug))
        })?;

        Self::parse(answer.stdout(), settings)
    }

    pub(crate) fn parse(json: &str, settings: Settings) -> Result<Self, ClosureError> {
        // A path that went away while Nix was listing has no information.
        let infos: BTreeMap<&str, Option<Info<'_>>> =
            serde_json::from_str(json).map_err(ClosureError::BadAnswer)?;

        let ids: HashMap<String, usize> = infos
            .keys()
            .enumerate()
            .map(|(id, path)| ((*path).to_owned(), id))
            .collect();

        let sizes = infos
            .values()
            .map(|info| info.as_ref().map_or(0, |info| info.nar_size))
            .collect();

        let mut keeps: Vec<Vec<usize>> = infos
            .values()
            .map(|info| {
                info.iter()
                    .flat_map(|info| {
                        let deriver = info.deriver.filter(|_| settings.derivations);
                        info.references.iter().copied().chain(deriver)
                    })
                    .filter_map(|path| ids.get(path).copied())
                    .collect()
            })
            .collect();

        if settings.outputs {
            for (path, kept) in infos.keys().zip(&mut keeps) {
                if Path::new(path).extension() == Some(OsStr::new("drv")) {
                    kept.extend(outputs(path).iter().filter_map(|path| ids.get(path)));
                }
            }
        }

        Ok(Self { ids, sizes, keeps })
    }

    #[must_use = "only looks up the paths"]
    pub fn knows<'a>(&self, mut paths: impl Iterator<Item = &'a str>) -> bool {
        paths.all(|path| self.ids.contains_key(path))
    }

    /// What the store could free if only `paths` were kept.
    pub(crate) fn unused<'a>(&self, paths: impl Iterator<Item = &'a str>) -> u64 {
        let mut kept = vec![false; self.sizes.len()];
        let mut waiting: Vec<usize> = self.ids_of(paths).collect();

        while let Some(id) = waiting.pop() {
            if let Some(seen @ false) = kept.get_mut(id) {
                *seen = true;
                waiting.extend(self.keeps.get(id).into_iter().flatten());
            }
        }

        self.sizes
            .iter()
            .zip(&kept)
            .filter(|(_, kept)| !**kept)
            .map(|(size, _)| size)
            .sum()
    }

    /// For each holder the size of what no other one keeps.
    pub(crate) fn alone(&self, holders: &[Vec<&str>]) -> Vec<u64> {
        let mut owners = vec![Owner::Nobody; self.sizes.len()];

        for (holder, paths) in holders.iter().enumerate() {
            let mut waiting: Vec<usize> = self.ids_of(paths.iter().copied()).collect();

            while let Some(id) = waiting.pop() {
                if let Some(owner) = owners.get_mut(id)
                    && owner.add(holder)
                {
                    waiting.extend(self.keeps.get(id).into_iter().flatten());
                }
            }
        }

        let mut alone = vec![0; holders.len()];

        for (owner, size) in owners.iter().zip(&self.sizes) {
            if let Owner::One(holder) = owner
                && let Some(sum) = alone.get_mut(*holder)
            {
                *sum += size;
            }
        }

        alone
    }

    #[cfg(test)]
    pub(crate) fn size_of(&self, paths: &std::collections::HashSet<&str>) -> u64 {
        self.ids_of(paths.iter().copied())
            .filter_map(|id| self.sizes.get(id))
            .sum()
    }

    fn ids_of<'a>(&self, paths: impl Iterator<Item = &'a str>) -> impl Iterator<Item = usize> {
        paths.filter_map(|path| self.ids.get(path).copied())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    Nobody,
    One(usize),
    Several,
}

impl Owner {
    /// Whether it changed, so what is below it has to be told too.
    const fn add(&mut self, holder: usize) -> bool {
        let next = match *self {
            Self::Nobody => Self::One(holder),
            Self::One(first) if first == holder => return false,
            Self::One(_) => Self::Several,
            Self::Several => return false,
        };

        *self = next;
        true
    }
}

impl Settings {
    fn read(exec: &Context) -> Self {
        let ask = |command: &[&str]| {
            let args = NIX_FEATURES.iter().chain(command);
            let invocation = Invocation::new("nix", args, TIMEOUT).failure(log::Level::Debug);

            checked(exec.run(invocation)?)
        };

        // Nix before 2.20 has only the second.
        ask(&["config", "show"])
            .or_else(|_| ask(&["show-config"]))
            .inspect_err(|error| {
                log::log!(
                    error.log_level(),
                    "cannot read the settings of Nix: {error}"
                );
            })
            .map_or_else(|_| Self::parse(""), |answer| Self::parse(answer.stdout()))
    }

    pub(crate) fn parse(config: &str) -> Self {
        let value = |name: &str| {
            config
                .lines()
                .filter_map(|line| line.split_once('='))
                .find(|(key, _)| key.trim() == name)
                .map(|(_, value)| value.trim() == "true")
        };

        Self {
            outputs: value("keep-outputs").unwrap_or(false),
            derivations: value("keep-derivations").unwrap_or(true),
        }
    }
}

/// Several derivations can have the same output, and the store database names only one of them.
fn outputs(derivation: &str) -> Vec<String> {
    let mut head = Vec::new();

    let read =
        File::open(derivation).and_then(|file| file.take(OUTPUTS_HEAD).read_to_end(&mut head));

    if let Err(error) = read {
        log::debug!("cannot read {derivation}: {error}");
    }

    output_paths(&String::from_utf8_lossy(&head))
}

fn output_paths(derivation: &str) -> Vec<String> {
    derivation
        .split_once(")],[")
        .map_or(derivation, |(outputs, _)| outputs)
        .split('"')
        .filter(|part| part.starts_with("/nix/store/"))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests;
