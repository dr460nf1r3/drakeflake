mod problem;
mod ssh;
mod version;

use std::collections::BTreeMap;
use std::path::Path;

use drakeflake_flake::{SystemKind, Target};
use drakeflake_fleet::{Expected, Node, Verdict, drop_shared_host_names};
pub use problem::FleetProblem;
use serde::{Deserialize, Serialize};
pub use ssh::write_ssh_config;
pub use version::supported_version;

use crate::cache::{Cache, CacheUse};
use crate::keyed;

const FLEET_FILE: &str = "fleet.json";
const SYSTEMS_FILE: &str = "fleet-systems.json";
const VERDICTS_FILE: &str = "fleet-verdicts.json";

/// In the cache of the flake folder alone, since the tray knows only the folder.
const TARGET_FILE: &str = "fleet-target.json";

#[derive(Serialize, Deserialize)]
struct StoredTarget {
    flake: String,
    kind: SystemKind,
    host: String,
}

/// The hive's node list for `fingerprint`, from the cache or from `evaluate`. Without a fingerprint nothing is stored.
pub fn fleet_nodes<E>(
    cache: &Cache,
    fingerprint: Option<&str>,
    cache_use: CacheUse,
    evaluate: impl FnOnce() -> Result<Vec<Node>, E>,
) -> Result<Vec<Node>, E> {
    let mut nodes = keyed::cached_or(cache, FLEET_FILE, fingerprint, cache_use, evaluate)?;
    drop_shared_host_names(&mut nodes);

    Ok(nodes)
}

/// The flake is no hive any more.
pub fn forget_nodes(cache: &Cache) {
    _ = cache.remove(FLEET_FILE);
}

/// Whether the last look at the flake found a hive.
#[must_use = "only looks for the node list"]
pub fn is_hive(cache: &Cache) -> bool {
    cache.contains(FLEET_FILE)
}

/// The expected systems of the last comparison, when it ran for `fingerprint`. Only a comparison the
/// user asks for evaluates them, so a load reads them from here or not at all.
#[must_use = "only reads the cache"]
pub fn cached_systems(cache: &Cache, fingerprint: &str) -> Option<BTreeMap<String, Expected>> {
    keyed::read(cache, SYSTEMS_FILE, fingerprint)
}

pub fn store_systems(cache: &Cache, fingerprint: &str, systems: &BTreeMap<String, Expected>) {
    keyed::write(cache, SYSTEMS_FILE, fingerprint, systems);
}

/// The verdicts of the comparison that [`cached_systems`] returns, empty when none are stored.
#[must_use = "only reads the cache"]
pub fn cached_verdicts(cache: &Cache, fingerprint: &str) -> BTreeMap<String, Verdict> {
    keyed::read(cache, VERDICTS_FILE, fingerprint).unwrap_or_default()
}

pub fn store_verdicts(cache: &Cache, fingerprint: &str, verdicts: &BTreeMap<String, Verdict>) {
    keyed::write(cache, VERDICTS_FILE, fingerprint, verdicts);
}

/// Notes which target's cache holds the node list and expected systems of the hive in `folder`.
/// The tray reads it, since the cache of a target is keyed by its host as well.
pub fn remember_fleet_target(root: Option<&Path>, folder: &str, target: &Target) {
    let stored = StoredTarget {
        flake: target.flake.clone(),
        kind: target.kind,
        host: target.host.as_str().to_owned(),
    };

    match serde_json::to_string(&stored) {
        Ok(text) => _ = Cache::for_flake_in(root, folder).write(TARGET_FILE, &text),
        Err(error) => log::warn!("cannot encode the fleet target: {error}"),
    }
}

/// The target the app last read the hive of `folder` with. `None` until the app read it once.
#[must_use = "only reads the cache"]
pub fn fleet_target(root: Option<&Path>, folder: &str) -> Option<Target> {
    let stored: StoredTarget = Cache::for_flake_in(root, folder)
        .read_parsed(TARGET_FILE, |text| serde_json::from_str(text))?;

    Some(Target {
        flake: stored.flake,
        host: stored.host.into(),
        kind: stored.kind,
    })
}

#[cfg(test)]
mod tests;
