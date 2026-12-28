use drakeflake_exec::unix_now;
use drakeflake_fleet::{Escalation, Node, NodeStatus, Reach, Reboot, TestLive};
use serde_json::{Map, Value, json};

use super::{Checked, FleetModel, Phase};
use crate::hub::fleet::{CheckNode, Dirty, FlakeRevisions, FleetStatus};
use crate::hub::{HubError, fleet};

/// A configuration revision this short could match many commits.
const MIN_REVISION_CHARS: usize = 7;
const DIRTY_SUFFIX: &str = "-dirty";
const KIB: u64 = 1024;

impl FleetModel {
    pub(super) fn attention(&self) -> i32 {
        let count = self
            .nodes
            .iter()
            .filter(|node| {
                self.checked
                    .get(&node.name)
                    .is_some_and(|checked| needs_attention(&checked.reach))
                    || self.out_of_sync(node)
            })
            .count();

        i32::try_from(count).unwrap_or(i32::MAX)
    }

    pub(super) fn check_every_node(&mut self) -> String {
        if self.phase != Phase::Ready {
            return String::new();
        }

        let nodes = self
            .nodes
            .iter()
            .filter_map(|node| self.check_node_of(node))
            .collect();

        self.start_check(nodes)
    }

    pub(super) fn check_named(&mut self, name: &str) -> String {
        let node = self
            .nodes
            .iter()
            .find(|node| node.name == name)
            .and_then(|node| self.check_node_of(node));

        self.start_check(node.into_iter().collect())
    }

    pub(super) fn is_check_due(&self) -> bool {
        let every = self.config.read(|config| config.fleet.status_every());
        let every = i64::try_from(every.as_secs()).unwrap_or(i64::MAX);

        self.last_check
            .is_none_or(|last| unix_now().saturating_sub(last) >= every)
    }

    pub(super) fn start_check(&mut self, nodes: Vec<CheckNode>) -> String {
        if self.checking || nodes.is_empty() {
            return String::new();
        }

        let names = nodes.iter().map(|node| node.name.clone()).collect();

        match fleet::check_status(&self.hub, nodes) {
            Ok(()) => {
                self.checking = true;
                self.checking_nodes = names;
                self.state_changed();
                String::new()
            }
            Err(HubError::Busy) => {
                log::debug!("fleet check skipped: an operation is running");
                String::new()
            }
            Err(error) => error.to_string(),
        }
    }

    pub(super) fn take_status(&mut self, mut found: FleetStatus) {
        self.checking = false;
        self.checking_nodes.clear();
        self.last_check = Some(found.checked_at);
        self.flake = found.flake;
        self.status_message = found
            .problem
            .map(|problem| problem.to_string())
            .unwrap_or_default();

        for (name, reach) in found.reach {
            let known = self.checked.get(&name);

            // A check from before a deploy can end after the check of that deploy.
            if known.is_some_and(|known| known.started > found.started) {
                continue;
            }

            let before = known.map(|known| reach_word(&known.reach));
            let after = reach_word(&reach);

            if before.is_some_and(|before| before != after) {
                self.hub.log(format!("Fleet: {name} is {after}"));
            }

            let pending = found.pending.remove(&name);

            self.checked.insert(
                name,
                Checked {
                    reach,
                    pending,
                    at: found.checked_at,
                    started: found.started,
                },
            );
        }
    }
}

/// The node's last check as one word, for the Console line when it changes.
pub const fn reach_word(reach: &Reach) -> &'static str {
    match reach {
        Reach::Online(_) => "online",
        Reach::Offline(_) => "offline",
        Reach::Failed(..) => "failed",
    }
}

/// Offline, failed, degraded, a live test deploy or a pending reboot. The drawer badge counts these.
pub fn needs_attention(reach: &Reach) -> bool {
    match reach {
        Reach::Online(status) => {
            status.state.as_deref() == Some("degraded")
                || status.test_live() == TestLive::Live
                || status.reboot == Reboot::Needed
        }
        Reach::Offline(_) | Reach::Failed(..) => true,
    }
}

/// The status columns of one row. Untrusted node text is passed as it is, QML shows it as plain text.
pub fn status_columns(
    node: &Node,
    reach: Option<&Reach>,
    checked_at: i64,
    flake: &FlakeRevisions,
) -> Map<String, Value> {
    let mut columns = Map::new();

    let (word, detail) = match reach {
        None => ("unchecked", None),
        Some(Reach::Online(_)) => ("online", None),
        Some(Reach::Offline(detail)) => ("offline", detail.as_deref()),
        Some(Reach::Failed(_, detail)) => ("failed", detail.as_deref()),
    };

    let escalation = matches!(reach, Some(Reach::Failed(Escalation::Refused, _)))
        && node.target_user.as_deref() != Some("root");

    columns.insert("reach".into(), json!(word));
    columns.insert("detail".into(), json!(detail.unwrap_or_default()));
    columns.insert("escalation".into(), json!(escalation));
    columns.insert(
        "attention".into(),
        json!(reach.is_some_and(needs_attention)),
    );
    columns.insert("checked_at".into(), json!(checked_at));

    if let Some(Reach::Online(status)) = reach {
        columns.extend(online_columns(status, flake));
    }

    columns
}

fn online_columns(status: &NodeStatus, flake: &FlakeRevisions) -> Map<String, Value> {
    let number = |value: Option<u64>| value.map_or_else(|| json!(-1_i32), |value| json!(value));
    let bytes = |kib: Option<u64>| number(kib.map(|kib| kib.saturating_mul(KIB)));

    let state = if status.is_nixos() {
        status.state.as_deref().unwrap_or_default()
    } else {
        "not_nixos"
    };

    let fields = json!({
        "state": state,
        "failed_units": status.failed_units.iter().map(drakeflake_fleet::UnitName::as_str).collect::<Vec<_>>(),
        "reboot": match status.reboot {
            Reboot::Needed => "needed",
            Reboot::NotNeeded => "no",
            Reboot::Unknown => "unknown",
        },
        "test_live": match status.test_live() {
            TestLive::Live => "yes",
            TestLive::NotLive => "no",
            TestLive::Unknown => "unknown",
        },
        "kernel": status.kernel.as_deref().unwrap_or_default(),
        "uptime": number(status.uptime_seconds),
        "deployed": status.deployed.map_or_else(|| json!(-1_i32), |at| json!(at)),
        "commit": commit_match(status.revision.as_deref(), flake),
        "revision": status.revision.as_deref().unwrap_or_default(),
        "nixpkgs": revision_match(status.nixpkgs_revision.as_deref(), flake.nixpkgs.as_deref()),
        "nixpkgs_revision": status.nixpkgs_revision.as_deref().unwrap_or_default(),
        "root_free": bytes(status.root_free),
        "nix_free": bytes(status.nix_free),
    });

    match fields {
        Value::Object(map) => map,
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_) => {
            Map::new()
        }
    }
}

/// `matches`, `differs`, `dirty` (the node runs a build of a dirty tree), `not_recorded` or `unknown`.
fn commit_match(revision: Option<&str>, flake: &FlakeRevisions) -> &'static str {
    let Some(revision) = revision else {
        return "not_recorded";
    };

    let (clean, from_dirty_tree) = revision
        .strip_suffix(DIRTY_SUFFIX)
        .map_or((revision, false), |clean| (clean, true));

    match revision_match(Some(clean), flake.commit.as_deref()) {
        "matches" if from_dirty_tree || flake.dirty == Dirty::Yes => "dirty",
        found => found,
    }
}

pub(super) fn revision_match(node: Option<&str>, flake: Option<&str>) -> &'static str {
    match (node, flake) {
        (Some(node), Some(flake)) if same_revision(node, flake) => "matches",
        (Some(_), Some(_)) => "differs",
        _ => "unknown",
    }
}

/// nixpkgs revisions in `nixos-version` may be cut to a prefix of the full hash.
fn same_revision(left: &str, right: &str) -> bool {
    let shorter = left.len().min(right.len());

    shorter >= MIN_REVISION_CHARS && left.get(..shorter) == right.get(..shorter)
}

#[cfg(test)]
mod tests;
