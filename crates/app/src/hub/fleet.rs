//! The Fleet page: hive detection, node list and node status.

mod bootstrap;
mod check;
mod compare;
mod deploy;
mod journal;
mod pending;
mod records;
mod rollback;
mod shell;
mod source;
mod status;
mod upkeep;

use std::path::Path;
use std::sync::Arc;

pub use bootstrap::{BootstrapEnd, BootstrapRequest, Bootstrapped, bootstrap};
pub use compare::{CompareRequest, FleetSystems, Systems, compare_systems};
pub use deploy::{
    DeployRequest, HealthReport, NodeChecks, NodeStates, ReviewRequest, Reviewed, UnitCheck,
    UnitList, deploy, review_deploy,
};
pub use drakeflake_evaluate::FleetProblem;
use drakeflake_evaluate::{Cache, CacheUse};
use drakeflake_flake::{Nix, Target};
use drakeflake_fleet::Node;
pub use drakeflake_fleet_check::CheckNode;
use drakeflake_fleet_check::{Programs, Supported, forget_builds};
pub use journal::{NodeLog, read_journal};
pub use pending::Pending;
pub use records::NodeRecords;
use records::{RecordFile, flake_key};
pub use rollback::{RollbackRequest, RolledBack, roll_back};
pub use shell::open_terminal;
use source::programs;
pub use status::{Dirty, FlakeRevisions, FleetStatus, check_status, now};
pub use upkeep::{Chore, ChoreState, ChoreStates, UpkeepRequest, upkeep};

use super::load::Loader;
use super::operations::Outcome;
use super::{Hub, LoadGeneration, Reply};

/// Whether a load reads the flake that is loaded already, as after a save or an install.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reload {
    SameFlake,
    OtherFlake,
}

#[derive(Debug)]
pub enum FleetMsg {
    /// A new load started. Rows of another flake belong to the previous one.
    Reset(Reload),
    Absent,
    Detected,
    Ready(FleetNodes),
    Failed(FleetProblem),
    /// A status check of these nodes started inside an operation. `Status` ends it.
    Checking(Vec<String>),
    Status(FleetStatus),
    /// Stored by an earlier comparison for the same fingerprint and read during the load.
    Systems(FleetSystems),
    Compared(Reply<FleetSystems, FleetProblem>),
    /// Where each node of the running deploy is.
    Progress(NodeStates),
    /// The deploy ended and its nodes were checked again.
    Deployed(Outcome),
    /// Where each node of the build of a review is.
    ReviewProgress(NodeStates),
    Reviewed(Reviewed),
    /// The roll back records of the loaded flake, after a load, a deploy or a roll back.
    Records(NodeRecords),
    /// The check after a deploy.
    Health(HealthReport),
    RolledBack {
        node: String,
        result: RolledBack,
    },
    /// The journal of one unit, or why it could not be read.
    Log(Box<NodeLog>),
    Bootstrapped(Bootstrapped),
    /// Where each node of the running maintenance is.
    Upkeep(ChoreStates),
    UpkeepEnded(Outcome),
}

#[derive(Debug)]
pub struct FleetNodes {
    pub nodes: Vec<Node>,
    pub local_host: Option<String>,
    pub version: String,
    /// The key of the flake folder in the settings and the roll back records.
    pub flake: String,
}

struct Request<'a> {
    cache: &'a Cache,
    fingerprint: Option<&'a str>,
    cache_use: CacheUse,
    records: Option<RecordFile>,
    /// Where the tray looks up which target cache holds this flake's node list.
    cache_root: Option<&'a Path>,
}

impl Loader<'_> {
    pub(super) fn load_fleet(self, cache: &Cache, fingerprint: Option<&str>) -> bool {
        let request = Request {
            cache,
            fingerprint,
            cache_use: CacheUse::Reuse,
            records: RecordFile::for_hub(self.caches),
            cache_root: self.caches.path(),
        };

        let programs = programs(self.nix, self.console, &self.session.fleet_settings());

        read_fleet(self.nix, self.target, &programs, &request, &|message| {
            if let FleetMsg::Failed(problem) = &message {
                self.warn(problem.to_string());
            }

            self.post(|mail| mail.fleet.post(message));
        });

        true
    }
}

/// Evaluates the node list again, ignoring the stored one.
pub fn reload_fleet(owner: &Arc<Hub>) {
    let (target, generation) = owner
        .session()
        .read(|state| (state.target.clone(), state.generation));

    let Some(target) = target else {
        log::debug!("no fleet to reload: no system is loaded");
        return;
    };

    owner.spawn_background("fleet", move |hub, nix| {
        read_again(hub, nix, &target, generation);
    });
}

fn read_again(hub: &Hub, nix: &Nix, target: &Target, generation: LoadGeneration) {
    let fingerprint = drakeflake_flake::fingerprint(nix, target)
        .inspect_err(|error| log::warn!("reloading the fleet without a fingerprint: {error}"))
        .ok();

    let request = Request {
        cache: &hub.caches().for_target(target),
        fingerprint: fingerprint.as_deref(),
        cache_use: CacheUse::Rebuild,
        records: RecordFile::for_hub(hub.caches()),
        cache_root: hub.caches().path(),
    };

    let programs = programs(nix, hub.console(), &hub.session().fleet_settings());

    if let Some(dir) = target.local_dir() {
        forget_builds(&dir);
    }

    log::info!("reloading the fleet of {}", target.flake);
    read_fleet(nix, target, &programs, &request, &|message| {
        let problem = if let FleetMsg::Failed(problem) = &message {
            Some(problem.to_string())
        } else {
            None
        };

        let posted = hub
            .session()
            .post_if_current(generation, || hub.mail.fleet.post(message));

        if let Some(problem) = problem.filter(|_| posted) {
            hub.log_warn(problem);
        }
    });
}

fn read_fleet(
    nix: &Nix,
    target: &Target,
    programs: &Programs<'_>,
    request: &Request<'_>,
    report: &dyn Fn(FleetMsg),
) {
    match drakeflake_flake::find_hive(nix, &target.flake) {
        Ok(None) => {
            drakeflake_evaluate::forget_nodes(request.cache);
            return report(FleetMsg::Absent);
        }
        Ok(Some(hive)) => {
            log::debug!("{} is a hive with schema {:?}", target.flake, hive.schema);
            report(FleetMsg::Detected);
        }
        Err(error) if error.is_cancelled() => return,
        Err(error) => return report(FleetMsg::Failed(FleetProblem::Hive(error))),
    }

    match fleet_nodes(nix, target, programs, request) {
        Ok(found) => {
            log::info!(
                "fleet of {}: {} nodes, colmena {}",
                target.flake,
                found.nodes.len(),
                found.version
            );
            drakeflake_evaluate::remember_fleet_target(request.cache_root, &found.flake, target);
            report(FleetMsg::Ready(found));

            let records = request
                .records
                .as_ref()
                .zip(target.local_dir())
                .map(|(file, dir)| file.of_flake(&flake_key(&dir)))
                .unwrap_or_default();

            // Rows kept over a reload still show the old records, so none is news too.
            report(FleetMsg::Records(records));

            if let Some(systems) = compare::cached(request.cache, request.fingerprint) {
                report(systems);
            }
        }
        Err(problem) if problem.is_cancelled() => {}
        Err(problem) => report(FleetMsg::Failed(problem)),
    }
}

fn fleet_nodes(
    nix: &Nix,
    target: &Target,
    programs: &Programs<'_>,
    request: &Request<'_>,
) -> Result<FleetNodes, FleetProblem> {
    let dir = target.local_dir().ok_or(FleetProblem::NotLocal)?;
    let Supported { colmena, version } = programs.colmena(&dir)?;

    let nodes = drakeflake_evaluate::fleet_nodes(
        request.cache,
        request.fingerprint,
        request.cache_use,
        || colmena.nodes(nix.context(), &dir),
    )
    .map_err(FleetProblem::Colmena)?;

    Ok(FleetNodes {
        nodes,
        local_host: drakeflake_flake::local_hostname(nix.context()),
        version: version.to_string(),
        flake: flake_key(&dir),
    })
}

#[cfg(test)]
mod tests;
