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

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub use bootstrap::{BootstrapEnd, BootstrapRequest, Bootstrapped, bootstrap};
pub use compare::{CompareRequest, Compared, FleetSystems, Origin, Systems, compare_systems};
pub use deploy::{
    DeployRequest, HealthReport, NodeChecks, NodeStates, ReviewRequest, Reviewed, UnitCheck,
    UnitList, deploy, review_deploy,
};
pub use drakeflake_evaluate::FleetProblem;
use drakeflake_evaluate::{Cache, NodeCache};
use drakeflake_flake::{Nix, Target};
use drakeflake_fleet::{Colmena, Node, Version};
pub use journal::{NodeLog, read_journal};
pub use pending::Pending;
pub use records::NodeRecords;
use records::{RecordFile, flake_key};
pub use rollback::{RollbackRequest, RolledBack, roll_back};
pub use shell::node_terminal_script;
use source::{forget_inputs, locate_colmena, real_path};
pub use status::{CheckNode, Dirty, FlakeRevisions, FleetStatus, Place, check_status, now};
pub use upkeep::{Chore, ChoreState, ChoreStates, UpkeepRequest, upkeep};

use super::load::Loader;
use super::operations::Outcome;
use super::{Hub, LoadGeneration, lock};

/// Read once per binary behind the links, since an update moves the link to another binary.
static VERSIONS: Mutex<BTreeMap<PathBuf, Version>> = Mutex::new(BTreeMap::new());

type Locate<'a> = dyn Fn(&Path) -> Result<Option<Colmena>, FleetProblem> + 'a;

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
    Systems(FleetSystems),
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
    use_cache: NodeCache,
    records: Option<RecordFile>,
    /// Where the tray looks up which target cache holds this flake's node list.
    cache_root: Option<&'a Path>,
}

impl Loader<'_> {
    pub(super) fn load_fleet(self, cache: &Cache, fingerprint: Option<&str>) -> bool {
        let request = Request {
            cache,
            fingerprint,
            use_cache: NodeCache::Reuse,
            records: RecordFile::for_hub(self.caches),
            cache_root: self.caches.path(),
        };

        let source = self.session.fleet_settings().colmena_source;
        let locate = |dir: &Path| locate_colmena(self.nix, self.console, dir, source);

        read_fleet(self.nix, self.target, &locate, &request, &|message| {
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
        use_cache: NodeCache::Refresh,
        records: RecordFile::for_hub(hub.caches()),
        cache_root: hub.caches().path(),
    };

    let source = hub.session().fleet_settings().colmena_source;
    let locate = |dir: &Path| locate_colmena(nix, hub.console(), dir, source);

    if let Some(dir) = target.local_dir() {
        forget_inputs(&dir);
    }

    log::info!("reloading the fleet of {}", target.flake);
    read_fleet(nix, target, &locate, &request, &|message| {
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
    locate: &Locate<'_>,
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

    match fleet_nodes(nix, target, locate, request) {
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
    locate: &Locate<'_>,
    request: &Request<'_>,
) -> Result<FleetNodes, FleetProblem> {
    let dir = target.local_dir().ok_or(FleetProblem::NotLocal)?;
    let colmena = locate(&dir)?.ok_or(FleetProblem::Missing)?;
    let version = supported_version(nix, &colmena)?;

    let nodes = drakeflake_evaluate::fleet_nodes(
        request.cache,
        request.fingerprint,
        request.use_cache,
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

fn supported_version(nix: &Nix, colmena: &Colmena) -> Result<Version, FleetProblem> {
    let program = real_path(colmena.program());

    if let Some(known) = lock(&VERSIONS).get(&program) {
        return Ok(known.clone());
    }

    let version = drakeflake_evaluate::supported_version(colmena, nix.context())?;
    lock(&VERSIONS).insert(program, version.clone());

    Ok(version)
}

#[cfg(test)]
mod tests;
