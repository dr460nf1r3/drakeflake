use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use drakeflake_evaluate::Cache;
use drakeflake_exec::LineSink;
use drakeflake_flake::{Nix, Target};
use drakeflake_fleet::{Expected, Verdict};
use drakeflake_fleet_check::{Programs, Supported};

use super::pending::verdicts;
use super::{FleetMsg, FleetProblem, programs};
use crate::hub::console::Console;
use crate::hub::job::Job;
use crate::hub::{Hub, HubError, Ticket};

pub type Systems = BTreeMap<String, Expected>;

#[derive(Debug)]
pub struct FleetSystems {
    pub systems: Systems,
    pub verdicts: BTreeMap<String, Verdict>,
}

#[derive(Debug, Clone, Default)]
pub struct CompareRequest {
    pub names: Vec<String>,
    /// The commit each node runs, for the nodes that run another one than the flake has.
    pub commits: BTreeMap<String, String>,
}

struct Comparison<'a> {
    nix: &'a Nix,
    dir: &'a Path,
    programs: &'a Programs<'a>,
    cache: &'a Cache,
    fingerprint: Option<&'a str>,
    output: &'a LineSink,
}

/// Evaluates the system of every node in `names` in the background.
/// Never called from the refresh timer, since a hive that imports from derivations builds here.
pub fn compare_systems(owner: &Arc<Hub>, request: CompareRequest) -> Result<Ticket, HubError> {
    let dir = owner
        .target()
        .ok_or(HubError::NoTarget)?
        .local_dir()
        .ok_or(HubError::NoLocalFlake)?;

    Ok(owner.ask_about_target(
        "fleet-compare",
        move |job, target| compared(job, target, &dir, &request),
        |mail, reply| mail.fleet.post(FleetMsg::Compared(reply)),
    ))
}

fn compared(
    job: &Job,
    target: &Target,
    dir: &Path,
    request: &CompareRequest,
) -> Result<FleetSystems, FleetProblem> {
    let (hub, nix) = (&job.hub, &job.nix);
    let programs = programs(nix, hub.console(), &hub.session().fleet_settings());

    // Taken before the evaluation, so an edit during it does not get these systems.
    let fingerprint = drakeflake_flake::fingerprint(nix, target)
        .inspect_err(|error| log::warn!("comparing the fleet without a fingerprint: {error}"))
        .ok();

    let comparison = Comparison {
        nix,
        dir,
        programs: &programs,
        cache: &hub.caches().for_target(target),
        fingerprint: fingerprint.as_deref(),
        output: &program_output(hub),
    };

    let _activity = hub
        .console()
        .activity("fleet-compare", "Comparing the fleet with the flake…");

    hub.log(format!(
        "Fleet: evaluating the system of {} nodes with colmena. A hive that imports from derivations builds them now.",
        request.names.len()
    ));

    let systems = compare(&comparison, &request.names)
        .inspect_err(|problem| report_failure(hub.console(), problem))?;

    let verdicts = find_verdicts(&comparison, hub.console(), request);
    store(&comparison, &systems, &verdicts);
    report(hub.console(), &systems);
    Ok(FleetSystems { systems, verdicts })
}

fn compare(comparison: &Comparison<'_>, names: &[String]) -> Result<Systems, FleetProblem> {
    comparison
        .programs
        .colmena(comparison.dir)?
        .colmena
        .expected_systems(
            comparison.nix.context(),
            comparison.dir,
            names,
            Some(comparison.output),
        )
        .map_err(FleetProblem::Colmena)
}

fn store(comparison: &Comparison<'_>, systems: &Systems, verdicts: &BTreeMap<String, Verdict>) {
    if let Some(fingerprint) = comparison.fingerprint {
        drakeflake_evaluate::store_systems(comparison.cache, fingerprint, systems);
        drakeflake_evaluate::store_verdicts(comparison.cache, fingerprint, verdicts);
    }
}

/// Without them the page only says less, so a failure is no failure of the comparison.
fn find_verdicts(
    comparison: &Comparison<'_>,
    console: &Console,
    request: &CompareRequest,
) -> BTreeMap<String, Verdict> {
    if request.commits.is_empty() {
        return BTreeMap::new();
    }

    let Ok(Supported {
        colmena,
        version: _,
    }) = comparison.programs.colmena(comparison.dir)
    else {
        return BTreeMap::new();
    };

    console.log(format!(
        "Fleet: evaluating {} nodes at the commits they run, to see whether newer commits change them.",
        request.commits.len()
    ));

    let context = comparison.nix.context();

    verdicts(&colmena, context, comparison.dir, &request.commits)
        .inspect_err(|error| {
            if !error.is_cancelled() {
                console.warn(format!(
                    "Fleet: cannot tell whether the newer commits change the nodes. {error}"
                ));
            }
        })
        .unwrap_or_default()
}

/// colmena's and Nix's stderr in the Console while the evaluation runs, builds included.
fn program_output(hub: &Arc<Hub>) -> LineSink {
    let hub = Arc::clone(hub);

    LineSink::new(move |line| {
        if !line.trim().is_empty() {
            hub.console().output(line);
        }
    })
}

/// The expected systems stored for `fingerprint`, posted after the node list during a load.
pub fn cached(cache: &Cache, fingerprint: Option<&str>) -> Option<FleetMsg> {
    let fingerprint = fingerprint?;
    let systems = drakeflake_evaluate::cached_systems(cache, fingerprint)?;

    log::debug!("expected systems of {} nodes from the cache", systems.len());
    Some(FleetMsg::Systems(FleetSystems {
        systems,
        verdicts: drakeflake_evaluate::cached_verdicts(cache, fingerprint),
    }))
}

fn report(console: &Console, systems: &Systems) {
    let mut broken = 0_usize;

    for (name, expected) in systems {
        if let Expected::Broken(error) = expected {
            broken = broken.saturating_add(1);
            console.warn(format!(
                "Fleet: the system of {name} does not evaluate: {}",
                error.as_deref().unwrap_or("Nix gave no message")
            ));
        }
    }

    console.log(format!(
        "Fleet: compared {} nodes with the flake, {broken} do not evaluate.",
        systems.len()
    ));
}

fn report_failure(console: &Console, problem: &FleetProblem) {
    if problem.is_cancelled() {
        console.log("Fleet: the comparison with the flake was cancelled.");
    } else {
        console.warn(format!(
            "Fleet: the comparison with the flake failed: {problem}"
        ));
    }
}

#[cfg(test)]
mod tests;
