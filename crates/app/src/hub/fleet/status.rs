use core::time::Duration;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use drakeflake_config::Fleet;
use drakeflake_exec::Context;
use drakeflake_flake::Nix;
use drakeflake_fleet::{Escalation, NodeName, Reach, StatusRequest, local_status};

use super::{FleetMsg, FleetProblem, Locate, locate_colmena, supported_version};
use crate::hub::{Hub, HubError};

const GIT_TIMEOUT: Duration = Duration::from_secs(20);
const SSH_CONFIG_FILE: &str = "fleet-ssh.conf";
const REFUSED_NAME: &str =
    "DrakeFlake does not pass this node name to colmena, since --on would read it as a selector.";

/// A node the model asks about. Only nodes with a target host, or this machine, are checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckNode {
    pub name: String,
    pub place: Place,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Remote,
    /// The node is this machine, so the script runs here without colmena.
    ThisMachine,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Dirty {
    Yes,
    No,
    #[default]
    Unknown,
}

/// What the nodes are compared with: the flake's own commit and its locked nixpkgs.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FlakeRevisions {
    pub commit: Option<String>,
    pub dirty: Dirty,
    pub nixpkgs: Option<String>,
}

struct Check<'a> {
    nix: &'a Nix,
    dir: &'a Path,
    /// Per node, from `status_timeout`.
    timeout: Duration,
    locate: &'a Locate<'a>,
    ssh_config: &'a dyn Fn() -> Option<PathBuf>,
}

#[derive(Debug)]
pub struct FleetStatus {
    pub reach: BTreeMap<String, Reach>,
    /// Seconds since the epoch.
    pub checked_at: i64,
    /// Orders two checks of a node that ran at the same time, on a clock that never jumps.
    pub started: Instant,
    pub problem: Option<FleetProblem>,
    pub flake: FlakeRevisions,
}

/// Reads the status of `nodes` in the background. Refused while an operation holds the slot,
/// since a deploy or a rebuild changes what the check would read.
pub fn check_status(owner: &Arc<Hub>, nodes: Vec<CheckNode>) -> Result<(), HubError> {
    if owner.operations().is_running() {
        return Err(HubError::Busy);
    }

    let target = owner.target().ok_or(HubError::NoTarget)?;
    let dir = target.local_dir().ok_or(HubError::NoLocalFlake)?;
    let generation = owner.session().generation();

    owner.spawn_background("fleet-status", move |hub, nix| {
        let source = hub.session().fleet_settings().colmena_source;
        let locate = |flake_dir: &Path| locate_colmena(nix, hub.console(), flake_dir, source);
        let status = status_now(hub, nix, &dir, &nodes, &locate);

        if status
            .problem
            .as_ref()
            .is_some_and(FleetProblem::is_cancelled)
        {
            return;
        }

        if let Some(problem) = &status.problem {
            hub.log_warn(format!("Fleet status check failed: {problem}"));
        }

        hub.session().post_if_current(generation, || {
            hub.mail().fleet.post(FleetMsg::Status(status));
        });
    });

    Ok(())
}

/// Nodes a deploy or a roll back reached, which are never this machine.
pub(super) fn remote(names: impl IntoIterator<Item = String>) -> Vec<CheckNode> {
    names
        .into_iter()
        .map(|name| CheckNode {
            name,
            place: Place::Remote,
        })
        .collect()
}

/// One status check of `nodes` with the current fleet settings, on the caller's thread.
pub(super) fn status_now(
    hub: &Hub,
    nix: &Nix,
    dir: &Path,
    nodes: &[CheckNode],
    locate: &Locate<'_>,
) -> FleetStatus {
    let _activity = hub.console().activity("fleet-status", checking_text(nodes));
    let settings = hub.session().fleet_settings();
    let check = Check {
        nix,
        dir,
        timeout: settings.status_timeout(),
        locate,
        ssh_config: &|| write_ssh_config(&settings),
    };

    read_status(&check, nodes)
}

fn read_status(check: &Check<'_>, nodes: &[CheckNode]) -> FleetStatus {
    let started = Instant::now();
    let mut reach = BTreeMap::new();

    let (local, remote): (Vec<&CheckNode>, Vec<&CheckNode>) = nodes
        .iter()
        .partition(|node| node.place == Place::ThisMachine);

    for node in local {
        let found = local_status(check.nix.context(), check.timeout).unwrap_or_else(|error| {
            Reach::Failed(Escalation::NotInvolved, Some(error.to_string()))
        });

        reach.insert(node.name.clone(), found);
    }

    let mut names = Vec::new();

    for node in remote {
        match node.name.parse::<NodeName>() {
            Ok(name) => names.push(name),
            Err(_) => {
                reach.insert(
                    node.name.clone(),
                    Reach::Failed(Escalation::NotInvolved, Some(REFUSED_NAME.to_owned())),
                );
            }
        }
    }

    let problem = remote_status(check, &names)
        .map(|found| reach.extend(found))
        .err();

    FleetStatus {
        reach,
        checked_at: now(),
        started,
        problem,
        flake: flake_revisions(check.nix.context(), check.dir),
    }
}

fn remote_status(
    check: &Check<'_>,
    names: &[NodeName],
) -> Result<BTreeMap<String, Reach>, FleetProblem> {
    if names.is_empty() {
        return Ok(BTreeMap::new());
    }

    let colmena = (check.locate)(check.dir)?.ok_or(FleetProblem::Missing)?;
    supported_version(check.nix, &colmena)?;

    let ssh_config = (check.ssh_config)();
    let request = StatusRequest {
        flake_dir: check.dir,
        nodes: names,
        timeout: check.timeout,
        ssh_config: ssh_config.as_deref(),
    };

    log::info!("checking the status of {} fleet nodes", names.len());
    colmena
        .status(check.nix.context(), &request)
        .map_err(FleetProblem::Colmena)
}

pub(super) fn write_ssh_config(settings: &Fleet) -> Option<PathBuf> {
    drakeflake_evaluate::write_ssh_config(SSH_CONFIG_FILE, settings.status_timeout())
}

fn flake_revisions(context: &Context, dir: &Path) -> FlakeRevisions {
    let git = |args: &[&str]| {
        let mut full = vec!["-C", dir.to_str()?];
        full.extend_from_slice(args);

        context
            .probe("git", full, GIT_TIMEOUT)
            .ok()
            .filter(drakeflake_exec::Captured::success)
            .map(drakeflake_exec::Captured::into_stdout)
    };

    let commit = git(&["rev-parse", "HEAD"])
        .map(|out| out.trim().to_owned())
        .filter(|commit| !commit.is_empty());

    let dirty = match git(&["status", "--porcelain", "--untracked-files=no"]) {
        Some(out) if out.trim().is_empty() => Dirty::No,
        Some(_) => Dirty::Yes,
        None => Dirty::Unknown,
    };

    let nixpkgs = drakeflake_flake::lock::read_lock(dir)
        .ok()
        .and_then(|inputs| inputs.into_iter().find(|input| input.name == "nixpkgs"))
        .and_then(|input| input.rev);

    FlakeRevisions {
        commit,
        dirty,
        nixpkgs,
    }
}

/// Seconds since the epoch, as status checks record their time.
pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_secs()).ok())
        .unwrap_or_default()
}

/// The status bar text while a check runs, for a timer check as well.
fn checking_text(nodes: &[CheckNode]) -> String {
    match nodes {
        [node] => format!("Checking the fleet node {}…", node.name),
        _ => format!("Checking {} fleet nodes…", nodes.len()),
    }
}

#[cfg(test)]
mod tests;
