use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use drakeflake_evaluate::Cache;
use drakeflake_exec::{CancelToken, LineSink};
use drakeflake_flake::Nix;
use drakeflake_fleet::Expected;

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
    pub origin: Origin,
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
pub fn compare_systems(owner: &Arc<Hub>, names: Vec<String>) -> Result<CancelToken, HubError> {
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

        let compared = {
            let _activity = hub
                .console()
                .activity("fleet-compare", "Comparing the fleet with the flake…");

            hub.log(format!(
                "Fleet: evaluating the system of {} nodes with colmena. A hive that imports from derivations builds them now.",
                names.len()
            ));

            compare(&comparison, &names)
        };

        report(hub.console(), &compared);

        hub.session().post_if_current(generation, || {
            hub.mail().fleet.post(FleetMsg::Systems(FleetSystems {
                compared,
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
        Ok(systems) => {
            if let Some(fingerprint) = comparison.fingerprint {
                drakeflake_evaluate::store_systems(comparison.cache, fingerprint, &systems);
            }

            Compared::Done(systems)
        }
        Err(problem) if problem.is_cancelled() => Compared::Cancelled,
        Err(problem) => Compared::Failed(problem),
    }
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
    let systems = drakeflake_evaluate::cached_systems(cache, fingerprint?)?;

    log::debug!("expected systems of {} nodes from the cache", systems.len());
    Some(FleetMsg::Systems(FleetSystems {
        compared: Compared::Done(systems),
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
