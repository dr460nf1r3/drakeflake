use std::collections::BTreeSet;

use drakeflake_fleet::Node;
use serde_json::{Value, json};

use super::{FleetModel, compare, sort, status};
use crate::hub::fleet::{CheckNode, Place};

impl FleetModel {
    pub(super) fn tag_list(&self) -> Value {
        let tags: BTreeSet<&str> = self
            .nodes
            .iter()
            .flat_map(|node| node.tags.iter().map(String::as_str))
            .collect();

        json!(tags)
    }

    /// nixos-anywhere needs disko disks to install, and never runs for this machine.
    fn bootstrappable(&self, node: &Node) -> bool {
        !node.disks.is_empty()
            && node.broken.is_none()
            && !node.is_this_machine(self.local_host.as_deref())
    }

    /// A node without a target host has nothing to check, unless it is this machine.
    pub(super) fn check_node_of(&self, node: &Node) -> Option<CheckNode> {
        let place = if node.is_this_machine(self.local_host.as_deref()) {
            Place::ThisMachine
        } else if node.target().is_some() {
            Place::Remote
        } else {
            return None;
        };

        node.broken.is_none().then(|| CheckNode {
            name: node.name.clone(),
            place,
        })
    }

    pub(super) fn row(&self, node: &Node) -> Value {
        let checked = self.checked.get(&node.name);
        let reach = checked.map(|checked| &checked.reach);
        let mut row = json!({
            "name": node.name,
            "target": node.target().unwrap_or_default(),
            "tags": node.tags,
            "system": node.system,
            "this_machine": node.is_this_machine(self.local_host.as_deref()),
            "build_on_target": node.build_on_target,
            "allow_local_deployment": node.allow_local_deployment,
            "keys": node.keys,
            "disks": node.disks,
            "broken": node.broken.is_some(),
            "error": node
                .broken
                .as_ref()
                .and_then(|broken| broken.first_line.as_deref())
                .unwrap_or_default(),
            "checkable": self.check_node_of(node).is_some(),
            "checking": self.checking_nodes.contains(&node.name),
            "bootstrappable": self.bootstrappable(node),
        });

        if let Value::Object(fields) = &mut row {
            fields.extend(status::status_columns(
                node,
                reach,
                checked.map_or(0, |checked| checked.at),
                &self.flake,
            ));
            fields.extend(compare::sync_columns(
                self.expected.get(&node.name),
                reach,
                self.effect(node),
            ));
            fields.insert(
                "pending".into(),
                compare::pending_json(checked, self.effect(node)),
            );
            fields.extend(self.deploy_columns(node));
            fields.extend(self.rollback_columns(node));
            fields.extend(self.upkeep_columns(node));
        }

        let keys = sort::sort_keys(&row);

        if let Value::Object(fields) = &mut row {
            fields.insert("sort".into(), keys);
        }

        row
    }
}
