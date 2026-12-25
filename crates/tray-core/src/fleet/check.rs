//! One status check of the hive in one flake folder, without the GUI. The node list and the
//! expected systems come from the caches the app wrote when it last read this hive.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use drakeflake_evaluate::{Cache, CacheUse, FleetProblem};
use drakeflake_exec::Context;
use drakeflake_flake::{Nix, Target};
use drakeflake_fleet::{Alerts, Colmena, Effect, Expected, Node, Observed, Reach};
use drakeflake_fleet_check::{Check, CheckNode, Programs};

type Fingerprint<'a> = dyn Fn(&Nix, &Target) -> Option<String> + 'a;

/// What a check needs from outside. Tests replace each part.
pub struct Sources<'a> {
    pub cache_root: Option<&'a Path>,
    pub settings: &'a drakeflake_config::Fleet,
    pub ssh_config: &'a dyn Fn() -> Option<PathBuf>,
    pub programs: &'a Programs<'a>,
    pub fingerprint: &'a Fingerprint<'a>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub nodes: usize,
    pub alerts: Alerts,
}

pub fn check_flake(
    nix: &Nix,
    folder: &str,
    sources: &Sources<'_>,
) -> Result<Checked, FleetProblem> {
    let target = drakeflake_evaluate::fleet_target(sources.cache_root, folder)
        .ok_or(FleetProblem::NotRead)?;

    let dir = target.local_dir().ok_or(FleetProblem::NotLocal)?;
    let colmena = sources.programs.colmena(&dir)?.colmena;
    let context = nix.context();
    let fingerprint = (sources.fingerprint)(nix, &target);
    let cache = Cache::for_target_in(sources.cache_root, &target);
    let nodes =
        drakeflake_evaluate::fleet_nodes(&cache, fingerprint.as_deref(), CacheUse::Reuse, || {
            colmena.nodes(context, &dir)
        })
        .map_err(FleetProblem::Colmena)?;

    let reach = node_status(context, &colmena, &dir, &nodes, sources)?;
    let expected = fingerprint
        .as_deref()
        .and_then(|fingerprint| compared(&cache, fingerprint, &reach));

    Ok(Checked {
        nodes: nodes.len(),
        alerts: Alerts::of(Observed {
            nodes: &nodes,
            reach: &reach,
            expected: expected.as_ref(),
        }),
    })
}

/// The systems of the last comparison, without the nodes that newer commits do not change.
fn compared(
    cache: &Cache,
    fingerprint: &str,
    reach: &BTreeMap<String, Reach>,
) -> Option<BTreeMap<String, Expected>> {
    let mut systems = drakeflake_evaluate::cached_systems(cache, fingerprint)?;

    for (name, verdict) in drakeflake_evaluate::cached_verdicts(cache, fingerprint) {
        if let Some(Reach::Online(status)) = reach.get(&name)
            && verdict.effect_on(status) == Some(Effect::Same)
        {
            systems.remove(&name);
        }
    }

    Some(systems)
}

/// The nodes the Fleet page asks. A name colmena would read as a selector is left out.
fn node_status(
    context: &Context,
    colmena: &Colmena,
    dir: &Path,
    nodes: &[Node],
    sources: &Sources<'_>,
) -> Result<BTreeMap<String, Reach>, FleetProblem> {
    let local = drakeflake_flake::local_hostname(context);
    let asked: Vec<CheckNode> = nodes
        .iter()
        .filter_map(|node| CheckNode::of(node, local.as_deref()))
        .collect();

    let checked = Check {
        context,
        flake_dir: dir,
        timeout: sources.settings.status_timeout(),
        colmena: &|| Ok(colmena.clone()),
        ssh_config: sources.ssh_config,
    }
    .run(&asked);

    for name in &checked.refused {
        drakeflake_log::debug!("not checking the node {name:?}");
    }

    checked.problem.map_or(Ok(checked.reach), Err)
}

#[cfg(test)]
mod tests;
