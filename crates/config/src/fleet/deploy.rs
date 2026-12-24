//! `[fleet.deploy]`: the defaults of the deploy sheet. Each key is one `colmena apply` flag.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::remembered::{FlakeDeploy, NodeDeploy};

/// colmena's own default for `--parallel`.
const COLMENA_PARALLEL: u32 = 10;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeployGoal {
    Build,
    Push,
    #[default]
    Switch,
    Boot,
    Test,
    DryActivate,
    UploadKeys,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildOnTarget {
    /// Each node's `deployment.buildOnTarget` decides.
    #[default]
    Hive,
    Always,
    Never,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Evaluator {
    #[default]
    Chunked,
    Streaming,
}

/// The fleet crate checks the name and the value before either reaches colmena.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeployNixOption {
    pub name: String,
    pub value: String,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "one on/off switch per colmena flag, as the settings file spells them"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FleetDeploy {
    pub goal: DeployGoal,
    /// `0` is no limit.
    pub parallel: u32,
    /// `0` is colmena's `auto`.
    pub eval_node_limit: u32,
    pub build_on_target: BuildOnTarget,
    pub keep_result: bool,
    pub upload_keys: bool,
    pub reboot: bool,
    pub substitute: bool,
    pub gzip: bool,
    pub force_replace_unknown_profiles: bool,
    pub evaluator: Evaluator,
    /// `0` deploys every node at once.
    pub wave_size: u32,
    pub canary: Vec<String>,
    pub safety_timer: bool,
    pub show_trace: bool,
    pub impure: bool,
    /// After the plain keys, since TOML writes an array of tables after them.
    pub nix_options: Vec<DeployNixOption>,
    /// The run-wide options last used in the deploy sheet, by flake folder.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub flakes: BTreeMap<String, FlakeDeploy>,
    /// The options of single nodes, by flake folder and node name.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub nodes: BTreeMap<String, BTreeMap<String, NodeDeploy>>,
}

impl Default for FleetDeploy {
    fn default() -> Self {
        Self {
            goal: DeployGoal::default(),
            parallel: COLMENA_PARALLEL,
            eval_node_limit: 0,
            build_on_target: BuildOnTarget::default(),
            keep_result: false,
            upload_keys: true,
            reboot: false,
            substitute: true,
            gzip: true,
            force_replace_unknown_profiles: false,
            evaluator: Evaluator::default(),
            wave_size: 0,
            canary: Vec::new(),
            safety_timer: false,
            show_trace: false,
            impure: false,
            nix_options: Vec::new(),
            flakes: BTreeMap::new(),
            nodes: BTreeMap::new(),
        }
    }
}

#[cfg(test)]
mod tests;
