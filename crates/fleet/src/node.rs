use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::FleetError;
use crate::target::bare;

/// One node of a hive as its deployment options describe it. Every field is untrusted hive text.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Node {
    pub name: String,
    pub target_host: Option<String>,
    pub target_port: Option<u16>,
    pub target_user: Option<String>,
    pub tags: Vec<String>,
    pub build_on_target: bool,
    pub allow_local_deployment: bool,
    pub replace_unknown_profiles: bool,
    /// Key names only. DrakeFlake never reads key contents.
    pub keys: Vec<String>,
    pub system: String,
    pub host_name: Option<String>,
    pub disks: Vec<String>,
    pub broken: Option<Broken>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Broken {
    /// Nix's own message, when an evaluation of this node alone could read it.
    pub first_line: Option<String>,
}

impl Node {
    /// colmena never sets `networking.hostName`, so the node name counts as well.
    #[must_use = "only compares the names"]
    pub fn is_this_machine(&self, local: Option<&str>) -> bool {
        local
            .filter(|local| !local.is_empty())
            .is_some_and(|local| self.name == local || self.host_name.as_deref() == Some(local))
    }

    /// `targetUser@targetHost:targetPort` as colmena reaches the node, `None` for a node without a host.
    #[must_use = "the address is only formatted"]
    pub fn target(&self) -> Option<String> {
        let host = self
            .target_host
            .as_deref()
            .map(bare)
            .filter(|host| !host.is_empty())?;

        let user = self
            .target_user
            .as_deref()
            .map_or_else(String::new, |user| format!("{user}@"));

        let host = if host.contains(':') {
            format!("[{host}]")
        } else {
            host.to_owned()
        };

        let port = self
            .target_port
            .map_or_else(String::new, |port| format!(":{port}"));

        Some(format!("{user}{host}{port}"))
    }
}

/// Reads the JSON object that the node list expression prints, sorted by node name.
pub fn parse_nodes(json: &str) -> Result<Vec<Node>, FleetError> {
    let nodes: BTreeMap<String, Node> =
        serde_json::from_str(json).map_err(FleetError::BadOutput)?;

    Ok(nodes
        .into_iter()
        .map(|(name, node)| Node { name, ..node })
        .collect())
}

/// Drops each `host_name` that several nodes share or that is the name of another node, as with the
/// NixOS default `nixos`. It does not say which of them a machine is.
pub fn drop_shared_host_names(nodes: &mut [Node]) {
    let mut uses: BTreeMap<String, usize> = BTreeMap::new();

    for node in nodes.iter() {
        let host_name = node.host_name.as_ref().filter(|host| **host != node.name);

        for name in [Some(&node.name), host_name].into_iter().flatten() {
            *uses.entry(name.clone()).or_default() += 1;
        }
    }

    for node in nodes {
        node.host_name = node
            .host_name
            .take()
            .filter(|host| uses.get(host) == Some(&1));
    }
}

#[cfg(test)]
mod tests;
