//! Which options other inputs add next to the ones in use.

use core::str::FromStr as _;
use std::collections::BTreeSet;
use std::path::Path;

use drakeflake_evaluate::Cache;
use drakeflake_flake::{Group, Nix, OptionSource, Target, Wanted, wanted_options_doc};
use drakeflake_render::{OptionName, PackageAttr, split_option_name};
use drakeflake_store::{
    Addition, OptionIndex, OptionSide, ValueSnapshot, additions, modules_in_use,
};

/// Where most modules are, so a new one counts even when no neighbour of it is used.
const MODULE_GROUPS: [&str; 2] = ["programs", "services"];

#[derive(Debug)]
pub enum NewOptions {
    Found(Vec<Addition>),
    /// The inputs were not updated since the options were first read.
    NothingOlder,
    Failed(String),
}

#[derive(Debug, Clone, Copy)]
pub enum Compared<'a> {
    BeforeLastUpdate,
    /// `None` when every input is the newest already.
    OtherLock(Option<&'a Path>),
}

struct Loaded {
    source: OptionSource,
    prefix: String,
    index: OptionIndex,
    values: ValueSnapshot,
}

struct Side<'a> {
    loaded: &'a Loaded,
    /// `None` when the loaded options are the newer ones.
    newer: Option<OptionIndex>,
    older: BTreeSet<String>,
}

impl Loaded {
    fn read(cache: &Cache, source: OptionSource) -> Option<Self> {
        Some(Self {
            prefix: source.prefix(),
            index: cache.options(&source)?,
            values: cache.values(&source)?,
            source,
        })
    }

    fn names(&self) -> BTreeSet<String> {
        self.index
            .iter()
            .map(|entry| entry.name.to_string())
            .collect()
    }
}

pub fn read(nix: &Nix, target: &Target, cache: &Cache, compared: Compared<'_>) -> NewOptions {
    let loaded: Vec<Loaded> = cache
        .trees(target.kind.into())
        .into_iter()
        .filter_map(|tree| Loaded::read(cache, tree))
        .collect();

    let mut sides = Vec::new();

    for tree in &loaded {
        let side = match compared {
            Compared::BeforeLastUpdate => match before_update(cache, tree) {
                Some(side) => side,
                None => continue,
            },
            Compared::OtherLock(None) => return NewOptions::Found(Vec::new()),
            Compared::OtherLock(Some(lock)) => match with_lock(nix, target, tree, lock) {
                Ok(side) => side,
                Err(error) => {
                    log::warn!("no new options: {error}");
                    return NewOptions::Failed(error);
                }
            },
        };

        sides.push(side);
    }

    if sides.is_empty() {
        return NewOptions::NothingOlder;
    }

    let sides: Vec<OptionSide<'_>> = sides
        .iter()
        .map(|side| OptionSide {
            prefix: &side.loaded.prefix,
            newer: side.newer.as_ref().unwrap_or(&side.loaded.index),
            older: &side.older,
            set: set_options(&side.loaded.values),
        })
        .collect();

    NewOptions::Found(additions(&sides, &packages(cache, &loaded)))
}

fn before_update<'a>(cache: &Cache, loaded: &'a Loaded) -> Option<Side<'a>> {
    Some(Side {
        newer: None,
        older: cache.names_before_update(&loaded.source)?,
        loaded,
    })
}

fn with_lock<'a>(
    nix: &Nix,
    target: &Target,
    loaded: &'a Loaded,
    lock: &Path,
) -> Result<Side<'a>, String> {
    let older = loaded.names();
    let wanted = wanted(&older, &loaded.prefix, &set_options(&loaded.values));
    let docs = wanted_options_doc(nix, target, &loaded.source, &wanted, lock)
        .map_err(|error| error.to_string())?;

    Ok(Side {
        newer: Some(OptionIndex::from_str(&docs).map_err(|error| error.to_string())?),
        older,
        loaded,
    })
}

fn set_options(values: &ValueSnapshot) -> Vec<&str> {
    values.user_set().map(|(name, _)| name.as_str()).collect()
}

/// The modules in use as a whole, and of the sets around them only what is not known.
fn wanted(older: &BTreeSet<String>, prefix: &str, set: &[&str]) -> Wanted {
    let used: BTreeSet<Vec<String>> = modules_in_use(older, prefix, set)
        .into_iter()
        .map(split_option_name)
        .collect();

    let roots: Vec<Vec<String>> = used
        .iter()
        .filter(|root| {
            (1..root.len())
                .filter_map(|length| root.get(..length))
                .all(|outer| !used.contains(outer))
        })
        .cloned()
        .collect();

    let groups: BTreeSet<Vec<String>> = roots
        .iter()
        .filter_map(|root| root.split_last())
        .map(|(_, group)| group.to_vec())
        .chain(MODULE_GROUPS.map(|group| vec![group.to_owned()]))
        .collect();

    let names: Vec<Vec<String>> = older
        .iter()
        .filter_map(|name| name.strip_prefix(prefix))
        .map(split_option_name)
        .collect();

    let groups = groups
        .into_iter()
        .map(|at| {
            let known: BTreeSet<&String> = names
                .iter()
                .filter_map(|name| name.strip_prefix(at.as_slice())?.first())
                .collect();

            Group {
                known: known.into_iter().cloned().collect(),
                at,
            }
        })
        .collect();

    Wanted { roots, groups }
}

fn packages(cache: &Cache, loaded: &[Loaded]) -> BTreeSet<String> {
    let homes = loaded.iter().flat_map(|tree| {
        tree.values
            .value(&OptionName::new(format!("{}home.packages", tree.prefix)))
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|package| package.get("_drakeflakeDrv")?.as_str())
            .map(package_name)
    });

    cache
        .installed()
        .iter()
        .map(PackageAttr::to_string)
        .chain(homes)
        .collect()
}

/// The name of a derivation ends before the first dash that a digit follows, as in Nix itself.
pub(in crate::hub) fn package_name(derivation: &str) -> String {
    derivation
        .match_indices('-')
        .filter_map(|(dash, _)| derivation.split_at_checked(dash))
        .find(|(_, rest)| {
            rest.chars()
                .nth(1)
                .is_some_and(|next| next.is_ascii_digit())
        })
        .map_or(derivation, |(name, _)| name)
        .to_owned()
}

#[cfg(test)]
mod tests;
