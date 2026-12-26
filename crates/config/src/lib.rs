mod blur;
mod error;
mod fleet;
mod known_system;
mod layout;
mod level;
mod load;
mod paths;
mod projects;
mod pulls;
mod save;
mod switches;
mod targets;
mod theme;
mod tray;

pub use blur::{BlurMode, Session, UnknownBlurMode, blur_env_override, effective_blur};
use drakeflake_render::HostName;
pub use error::ConfigError;
pub use fleet::{
    BootstrapBuildOn, BootstrapPhase, BuildOnTarget, DeployGoal, DeployNixOption, Evaluator,
    FlakeDeploy, Fleet, FleetBootstrap, FleetDeploy, FleetNumber, FleetOutOfRange, HardwareConfig,
    NodeBootstrap, NodeDeploy, ProgramSource, StatusRefresh, UnknownChoice,
};
pub use known_system::{Systems, app_busy, app_busy_path};
pub use layout::{
    LayoutConfig, LayoutMode, LayoutRule, LayoutRuleError, RulesTextError, UnknownLayoutMode,
};
pub use level::{log_level_name, parse_log_level};
pub use load::{Loaded, load, load_from};
use log::LevelFilter;
pub use paths::{DEFAULT_DARWIN_FLAKE_PATH, DEFAULT_FLAKE_PATH, config_path, default_flake_path};
pub use projects::Projects;
pub use pulls::{BadPullSetting, PullCheck, PullRequests};
pub use save::save_to;
use serde::{Deserialize, Serialize};
pub use switches::{Enabled, Interval, OutOfRange, UnknownInterval};
pub use targets::{BadTargetName, Direction, SavedTarget, TargetName, Targets, TargetsError};
pub use theme::desktop_theme_name;
pub use tray::{
    Report, Tray, UnknownReport, fleet_busy, fleet_busy_path, tray_lock_path, tray_running,
};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    /// First, since TOML writes plain keys before the tables.
    #[serde(flatten)]
    pub targets: Targets,
    #[serde(default)]
    pub general: General,
    #[serde(default)]
    pub layout: LayoutConfig,
    #[serde(default)]
    pub tray: Tray,
    #[serde(default)]
    pub fleet: Fleet,
    #[serde(default)]
    pub pull_requests: PullRequests,
    #[serde(default)]
    pub projects: Projects,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub highlight_theme: String,
    #[serde(with = "level")]
    pub log_level: LevelFilter,
    pub blur: BlurMode,
    pub auto_commit: bool,
    /// The question marks that explain a word.
    pub show_terms: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            highlight_theme: String::new(),
            log_level: LevelFilter::Info,
            blur: BlurMode::default(),
            auto_commit: true,
            show_terms: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Nix {
    pub flake_path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host: Option<HostName>,
    /// `nixos`, `darwin` or `home`, since a flake can use one name for all three. Missing in older files.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_path: Option<String>,
}

impl Default for Nix {
    fn default() -> Self {
        Self {
            flake_path: default_flake_path().to_owned(),
            host: None,
            kind: None,
            managed_path: None,
        }
    }
}

impl Config {
    pub fn save(&self) -> Result<(), ConfigError> {
        save_to(self, &config_path()?)
    }
}

#[cfg(test)]
mod tests;
