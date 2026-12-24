use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use drakeflake_evaluate::Cache;
use drakeflake_exec::{CancelToken, LineSink};
use drakeflake_flake::Nix;
use drakeflake_fleet::{Expected, Verdict};

use super::pending::verdicts;
use super::{FleetMsg, FleetProblem, Locate, locate_colmena, supported_version};
use crate::hub::console::Console;
use crate::hub::{Hub, HubError};

pub type Systems = BTreeMap<String, Expected>;

/// Who started the comparison. After a deploy, only one the user asked for runs again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    User,
    /// Stored by an earlier comparison for the same fingerprint and read during the load.
    Cache,
}

#[derive(Debug)]
pub enum Compared {
    Done(Systems),
    Failed(FleetProblem),
    Cancelled,
}

#[derive(Debug)]
pub struct FleetSystems {
    pub compared: Compared,
    pub verdicts: BTreeMap<String, Verdict>,
    pub origin: Origin,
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
    locate: &'a Locate<'a>,
    cache: &'a Cache,
    fingerprint: Option<&'a str>,
    output: &'a LineSink,
}

/// Evaluates the system of every node in `names` in the background. The returned token cancels it.
/// Never called from the refresh timer, since a hive that imports from derivations builds here.
pub fn compare_systems(owner: &Arc<Hub>, request: CompareRequest) -> Result<CancelToken, HubError> {
    let target = owner.target().ok_or(HubError::NoTarget)?;
    let dir = target.local_dir().ok_or(HubError::NoLocalFlake)?;
    let generation = owner.session().generation();

    Ok(owner.spawn_cancellable("fleet-compare", move |hub, nix| {
        let source = hub.session().fleet_settings().colmena_source;
        let locate =
            |flake_dir: &Path| locate_colmena(nix, hub.console(), flake_dir, source);

        // Taken before the evaluation, so an edit during it does not get these systems.
        let fingerprint = drakeflake_flake::fingerprint(nix, &target)
            .inspect_err(|error| log::warn!("comparing the fleet without a fingerprint: {error}"))
            .ok();

        let comparison = Comparison {
            nix,
            dir: &dir,
            locate: &locate,
            cache: &hub.caches().for_target(&target),
            fingerprint: fingerprint.as_deref(),
            output: &program_output(hub),
        };

        let (compared, verdicts) = {
            let _activity = hub
                .console()
                .activity("fleet-compare", "Comparing the fleet with the flake…");

            hub.log(format!(
                "Fleet: evaluating the system of {} nodes with colmena. A hive that imports from derivations builds them now.",
                request.names.len()
            ));

            let compared = compare(&comparison, &request.names);
            let verdicts = find_verdicts(&comparison, hub.console(), &compared, &request);
            store(&comparison, &compared, &verdicts);
            (compared, verdicts)
        };

        report(hub.console(), &compared);

        hub.session().post_if_current(generation, || {
            hub.mail().fleet.post(FleetMsg::Systems(FleetSystems {
                compared,
                verdicts,
                origin: Origin::User,
            }));
        });
    }))
}

fn compare(comparison: &Comparison<'_>, names: &[String]) -> Compared {
    let evaluated = (|| {
        let colmena = (comparison.locate)(comparison.dir)?.ok_or(FleetProblem::Missing)?;
        supported_version(comparison.nix, &colmena)?;

        colmena
            .expected_systems(
                comparison.nix.context(),
                comparison.dir,
                names,
                Some(comparison.output),
            )
            .map_err(FleetProblem::Colmena)
    })();

    match evaluated {
        Ok(systems) => Compared::Done(systems),
        Err(problem) if problem.is_cancelled() => Compared::Cancelled,
        Err(problem) => Compared::Failed(problem),
    }
}

fn store(comparison: &Comparison<'_>, compared: &Compared, verdicts: &BTreeMap<String, Verdict>) {
    if let (Compared::Done(systems), Some(fingerprint)) = (compared, comparison.fingerprint) {
        drakeflake_evaluate::store_systems(comparison.cache, fingerprint, systems);
        drakeflake_evaluate::store_verdicts(comparison.cache, fingerprint, verdicts);
    }
}

/// Without them the page only says less, so a failure is no failure of the comparison.
fn find_verdicts(
    comparison: &Comparison<'_>,
    console: &Console,
    compared: &Compared,
    request: &CompareRequest,
) -> BTreeMap<String, Verdict> {
    if request.commits.is_empty() || !matches!(compared, Compared::Done(_)) {
        return BTreeMap::new();
    }

    let Ok(Some(colmena)) = (comparison.locate)(comparison.dir) else {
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
        compared: Compared::Done(systems),
        verdicts: drakeflake_evaluate::cached_verdicts(cache, fingerprint),
        origin: Origin::Cache,
    }))
}

fn report(console: &Console, compared: &Compared) {
    match compared {
        Compared::Done(systems) => {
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
        Compared::Failed(problem) => {
            console.warn(format!(
                "Fleet: the comparison with the flake failed: {problem}"
            ));
        }
        Compared::Cancelled => console.log("Fleet: the comparison with the flake was cancelled."),
    }
}

#[cfg(test)]
mod tests;
