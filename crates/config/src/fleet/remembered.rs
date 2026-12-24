//! Deploy options the deploy sheet remembers for one flake folder or one node of it. An unset
//! field falls back to the plain `[fleet.deploy]` key of the same name.

use serde::{Deserialize, Serialize};

use super::deploy::{BuildOnTarget, DeployGoal, DeployNixOption, Evaluator};

/// `[fleet.deploy.flakes."<flake folder>"]`: every deploy option, each one optional.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FlakeDeploy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal: Option<DeployGoal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parallel: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eval_node_limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build_on_target: Option<BuildOnTarget>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keep_result: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upload_keys: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reboot: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub substitute: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gzip: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_replace_unknown_profiles: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evaluator: Option<Evaluator>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wave_size: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canary: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub safety_timer: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_trace: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impure: Option<bool>,
    /// Last, since TOML writes an array of tables after the plain keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nix_options: Option<Vec<DeployNixOption>>,
}

/// `[fleet.deploy.nodes."<flake folder>".<node>]`: the options colmena applies to each node on
/// its own. A node's entry stays while the node is gone from the hive.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NodeDeploy {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal: Option<DeployGoal>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build_on_target: Option<BuildOnTarget>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upload_keys: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reboot: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub substitute: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gzip: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub force_replace_unknown_profiles: Option<bool>,
}

impl NodeDeploy {
    #[must_use = "only reads the options"]
    pub const fn is_empty(&self) -> bool {
        self.goal.is_none()
            && self.build_on_target.is_none()
            && self.upload_keys.is_none()
            && self.reboot.is_none()
            && self.substitute.is_none()
            && self.gzip.is_none()
            && self.force_replace_unknown_profiles.is_none()
    }
}

#[cfg(test)]
mod tests;
