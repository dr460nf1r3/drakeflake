//! One status check of the hive in one flake folder, without the GUI. The node list and the
//! expected systems come from the caches the app wrote when it last read this hive.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use drakeflake_evaluate::{Cache, FleetProblem, NodeCache};
use drakeflake_exec::Context;
use drakeflake_flake::{Nix, Target};
use drakeflake_fleet::{
    Alerts, COLMENA_ENV, Colmena, Effect, Escalation, Expected, Node, NodeName, Observed, Reach,
    StatusRequest, local_status,
};

type Locate<'a> = dyn Fn(&Nix, &Path) -> Result<Option<PathBuf>, FleetProblem> + 'a;
type Fingerprint<'a> = dyn Fn(&Nix, &Target) -> Option<String> + 'a;

/// What a check needs from outside. Tests replace each part.
pub struct Sources<'a> {
    pub cache_root: Option<&'a Path>,
    pub settings: &'a drakeflake_config::Fleet,
    pub ssh_config: Option<&'a Path>,
    pub locate: &'a Locate<'a>,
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
    let program = (sources.locate)(nix, &dir)?.ok_or(FleetProblem::Missing)?;
    let colmena = Colmena::new(program);
    let context = nix.context();

    drakeflake_evaluate::supported_version(&colmena, context)?;

    let fingerprint = (sources.fingerprint)(nix, &target);
    let cache = Cache::for_target_in(sources.cache_root, &target);
    let nodes =
        drakeflake_evaluate::fleet_nodes(&cache, fingerprint.as_deref(), NodeCache::Reuse, || {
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

/// Only nodes with a target host are asked, and this machine runs the script itself, as on the
/// Fleet page. A name colmena would read as a selector is left out.
fn node_status(
    context: &Context,
    colmena: &Colmena,
    dir: &Path,
    nodes: &[Node],
    sources: &Sources<'_>,
) -> Result<BTreeMap<String, Reach>, FleetProblem> {
    let timeout = sources.settings.status_timeout();
    let local = drakeflake_flake::local_hostname(context);
    let (here, remote): (Vec<&Node>, Vec<&Node>) = nodes
        .iter()
        .filter(|node| node.broken.is_none())
        .partition(|node| node.is_this_machine(local.as_deref()));

    let names: Vec<NodeName> = remote
        .iter()
        .filter(|node| node.target().is_some())
        .filter_map(|node| {
            node.name
                .parse()
                .inspect_err(|_| drakeflake_log::debug!("not checking the node {:?}", node.name))
                .ok()
        })
        .collect();

    let request = StatusRequest {
        flake_dir: dir,
        nodes: &names,
        timeout,
        ssh_config: sources.ssh_config,
    };

    let mut reach = colmena
        .status(context, &request)
        .map_err(FleetProblem::Colmena)?;

    for node in here {
        let found = local_status(context, timeout).unwrap_or_else(|error| {
            Reach::Failed(Escalation::NotInvolved, Some(error.to_string()))
        });

        reach.insert(node.name.clone(), found);
    }

    Ok(reach)
}

/// `DRAKEFLAKE_COLMENA` first, then the setting, as in the app.
pub fn locate_colmena(
    nix: &Nix,
    dir: &Path,
    source: drakeflake_config::ProgramSource,
) -> Result<Option<PathBuf>, FleetProblem> {
    if let Some(path) = std::env::var_os(COLMENA_ENV).filter(|path| !path.is_empty()) {
        return Ok(Some(PathBuf::from(path)));
    }

    let from_input = match source {
        drakeflake_config::ProgramSource::Path => None,
        drakeflake_config::ProgramSource::FlakeInput => {
            drakeflake_flake::colmena_from_input(nix, dir).map_err(FleetProblem::InputBuild)?
        }
    };

    Ok(from_input.or_else(|| drakeflake_fs::find_in_path(&std::env::var_os("PATH")?, "colmena")))
}

#[cfg(test)]
mod tests;
