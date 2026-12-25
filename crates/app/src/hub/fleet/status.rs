use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use drakeflake_config::Fleet;
use drakeflake_exec::Context;
use drakeflake_flake::Nix;
use drakeflake_fleet::{Colmena, Escalation, Reach};
use drakeflake_fleet_check::{Check, CheckNode, Checked, Place};
use drakeflake_git::Repository;

use super::pending::{Pending, pending};
use super::{FleetMsg, FleetProblem, programs};
use crate::hub::{Hub, HubError};

const SSH_CONFIG_FILE: &str = "fleet-ssh.conf";
const REFUSED_NAME: &str =
    "DrakeFlake does not pass this node name to colmena, since --on would read it as a selector.";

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

#[derive(Debug)]
pub struct FleetStatus {
    pub reach: BTreeMap<String, Reach>,
    /// Seconds since the epoch.
    pub checked_at: i64,
    /// Orders two checks of a node that ran at the same time, on a clock that never jumps.
    pub started: Instant,
    pub problem: Option<FleetProblem>,
    pub flake: FlakeRevisions,
    /// By node, for the ones that recorded a commit of this repository.
    pub pending: BTreeMap<String, Pending>,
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
        let programs = programs(nix, hub.console(), &hub.session().fleet_settings());
        let status = status_now(hub, nix, &dir, &nodes, &|| {
            programs.colmena(&dir).map(|found| found.colmena)
        });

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
    colmena: &dyn Fn() -> Result<Colmena, FleetProblem>,
) -> FleetStatus {
    let _activity = hub.console().activity("fleet-status", checking_text(nodes));
    let settings = hub.session().fleet_settings();
    let started = Instant::now();

    let Checked {
        mut reach,
        refused,
        problem,
    } = Check {
        context: nix.context(),
        flake_dir: dir,
        timeout: settings.status_timeout(),
        colmena,
        ssh_config: &|| write_ssh_config(&settings),
    }
    .run(nodes);

    reach.extend(refused.into_iter().map(|name| {
        let why = Reach::Failed(Escalation::NotInvolved, Some(REFUSED_NAME.to_owned()));
        (name, why)
    }));

    FleetStatus {
        pending: pending(nix.context(), dir, &reach),
        reach,
        checked_at: now(),
        started,
        problem,
        flake: flake_revisions(nix.context(), dir),
    }
}

pub(super) fn write_ssh_config(settings: &Fleet) -> Option<PathBuf> {
    drakeflake_evaluate::write_ssh_config(SSH_CONFIG_FILE, settings.status_timeout())
}

fn flake_revisions(context: &Context, dir: &Path) -> FlakeRevisions {
    let repository = Repository::at(context, dir);

    let dirty = match repository.has_tracked_changes() {
        Some(false) => Dirty::No,
        Some(true) => Dirty::Yes,
        None => Dirty::Unknown,
    };

    let nixpkgs = drakeflake_flake::lock::read_lock(dir)
        .ok()
        .and_then(|inputs| inputs.into_iter().find(|input| input.name == "nixpkgs"))
        .and_then(|input| input.rev);

    FlakeRevisions {
        commit: repository.commit("HEAD"),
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
