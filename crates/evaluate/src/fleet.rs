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

use crate::cache::{Cache, FLEET_FILE, SYSTEMS_FILE, VERDICTS_FILE};

/// In the cache of the flake folder alone, since the tray knows only the folder.
const TARGET_FILE: &str = "fleet-target.json";

#[derive(Serialize, Deserialize)]
struct StoredTarget {
    flake: String,
    kind: SystemKind,
    host: String,
}

/// Whether a node list stored for the same fingerprint may stand in for an evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeCache {
    Reuse,
    Refresh,
}

#[derive(Deserialize)]
struct Cached {
    fingerprint: String,
    nodes: Vec<Node>,
}

#[derive(Serialize)]
struct CachedRef<'a> {
    fingerprint: &'a str,
    nodes: &'a [Node],
}

#[derive(Deserialize)]
struct CachedSystems {
    fingerprint: String,
    systems: BTreeMap<String, Expected>,
}

#[derive(Serialize)]
struct CachedSystemsRef<'a> {
    fingerprint: &'a str,
    systems: &'a BTreeMap<String, Expected>,
}

#[derive(Deserialize)]
struct CachedVerdicts {
    fingerprint: String,
    verdicts: BTreeMap<String, Verdict>,
}

#[derive(Serialize)]
struct CachedVerdictsRef<'a> {
    fingerprint: &'a str,
    verdicts: &'a BTreeMap<String, Verdict>,
}

/// The hive's node list for `fingerprint`, from the cache or from `evaluate`. Without a fingerprint nothing is stored.
pub fn fleet_nodes<E>(
    cache: &Cache,
    fingerprint: Option<&str>,
    use_cache: NodeCache,
    evaluate: impl FnOnce() -> Result<Vec<Node>, E>,
) -> Result<Vec<Node>, E> {
    if use_cache == NodeCache::Reuse
        && let Some(nodes) = fingerprint.and_then(|fingerprint| cached(cache, fingerprint))
    {
        log::debug!("node list from the cache ({} nodes)", nodes.len());
        return Ok(identified(nodes));
    }

    let nodes = evaluate()?;

    if let Some(fingerprint) = fingerprint {
        store(cache, fingerprint, &nodes);
    }

    Ok(identified(nodes))
}

/// The flake is no hive any more. `KRunner` offers the Fleet page for as long as the file is there.
pub fn forget_nodes(cache: &Cache) {
    _ = cache.remove(FLEET_FILE);
}

fn identified(mut nodes: Vec<Node>) -> Vec<Node> {
    drop_shared_host_names(&mut nodes);
    nodes
}

fn cached(cache: &Cache, fingerprint: &str) -> Option<Vec<Node>> {
    let stored: Cached = cache.read_parsed(FLEET_FILE, |text| serde_json::from_str(text))?;

    (stored.fingerprint == fingerprint).then_some(stored.nodes)
}

/// A node list that cannot be stored is evaluated again next time, so a failure is only logged.
fn store(cache: &Cache, fingerprint: &str, nodes: &[Node]) {
    match serde_json::to_string(&CachedRef { fingerprint, nodes }) {
        Ok(text) => _ = cache.write(FLEET_FILE, &text),
        Err(error) => log::warn!("cannot encode the node list: {error}"),
    }
}

/// The expected systems of the last comparison, when it ran for `fingerprint`. Only a comparison the
/// user asks for evaluates them, so a load reads them from here or not at all.
#[must_use = "only reads the cache"]
pub fn cached_systems(cache: &Cache, fingerprint: &str) -> Option<BTreeMap<String, Expected>> {
    let stored: CachedSystems =
        cache.read_parsed(SYSTEMS_FILE, |text| serde_json::from_str(text))?;

    (stored.fingerprint == fingerprint).then_some(stored.systems)
}

/// Systems that cannot be stored are compared again next time, so a failure is only logged.
pub fn store_systems(cache: &Cache, fingerprint: &str, systems: &BTreeMap<String, Expected>) {
    let stored = CachedSystemsRef {
        fingerprint,
        systems,
    };

    match serde_json::to_string(&stored) {
        Ok(text) => _ = cache.write(SYSTEMS_FILE, &text),
        Err(error) => log::warn!("cannot encode the expected systems: {error}"),
    }
}

/// The verdicts of the comparison that [`cached_systems`] returns, empty when none are stored.
#[must_use = "only reads the cache"]
pub fn cached_verdicts(cache: &Cache, fingerprint: &str) -> BTreeMap<String, Verdict> {
    cache
        .read_parsed(VERDICTS_FILE, |text| {
            serde_json::from_str::<CachedVerdicts>(text)
        })
        .filter(|stored| stored.fingerprint == fingerprint)
        .map(|stored| stored.verdicts)
        .unwrap_or_default()
}

pub fn store_verdicts(cache: &Cache, fingerprint: &str, verdicts: &BTreeMap<String, Verdict>) {
    let stored = CachedVerdictsRef {
        fingerprint,
        verdicts,
    };

    match serde_json::to_string(&stored) {
        Ok(text) => _ = cache.write(VERDICTS_FILE, &text),
        Err(error) => log::warn!("cannot encode the verdicts on the nodes: {error}"),
    }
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
