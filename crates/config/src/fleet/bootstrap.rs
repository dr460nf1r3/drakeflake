//! `[fleet.bootstrap]`: the defaults of the bootstrap sheet. Each key is one nixos-anywhere flag.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BootstrapPhase {
    Kexec,
    Disko,
    Install,
    Reboot,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BootstrapBuildOn {
    #[default]
    Auto,
    Local,
    Remote,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HardwareConfig {
    #[default]
    None,
    NixosFacter,
    NixosGenerateConfig,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "one on/off switch per nixos-anywhere flag, as the settings file spells them"
)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FleetBootstrap {
    pub phases: Vec<BootstrapPhase>,
    pub build_on: BootstrapBuildOn,
    pub hardware_config: HardwareConfig,
    pub copy_host_keys: bool,
    pub substitute_on_destination: bool,
    pub print_build_logs: bool,
    pub show_trace: bool,
    pub debug: bool,
    /// The options of single nodes, by flake folder and node name.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub nodes: BTreeMap<String, BTreeMap<String, NodeBootstrap>>,
}

/// `[fleet.bootstrap.nodes."<flake folder>".<node>]`: each field optional, an unset one falls back
/// to the plain `[fleet.bootstrap]` key. A node's entry stays while the node is gone from the hive.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NodeBootstrap {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phases: Option<Vec<BootstrapPhase>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build_on: Option<BootstrapBuildOn>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hardware_config: Option<HardwareConfig>,
    /// Where the hardware config of this node is written, inside the flake folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hardware_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copy_host_keys: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub substitute_on_destination: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print_build_logs: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub show_trace: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug: Option<bool>,
}

impl Default for FleetBootstrap {
    fn default() -> Self {
        Self {
            phases: vec![
                BootstrapPhase::Kexec,
                BootstrapPhase::Disko,
                BootstrapPhase::Install,
                BootstrapPhase::Reboot,
            ],
            build_on: BootstrapBuildOn::default(),
            hardware_config: HardwareConfig::default(),
            copy_host_keys: true,
            substitute_on_destination: true,
            print_build_logs: false,
            show_trace: false,
            debug: false,
            nodes: BTreeMap::new(),
        }
    }
}

#[cfg(test)]
mod tests;
