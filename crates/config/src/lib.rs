mod blur;
mod error;
mod layout;
mod level;
mod load;
mod paths;
mod save;
mod switches;
mod theme;
mod tray;

pub use blur::{BlurMode, Session, UnknownBlurMode, blur_env_override, effective_blur};
use drakeflake_render::HostName;
pub use error::ConfigError;
pub use layout::{
    LayoutConfig, LayoutMode, LayoutRule, LayoutRuleError, RulesTextError, UnknownLayoutMode,
};
pub use level::{log_level_name, parse_log_level};
pub use load::{Loaded, load, load_from};
use log::LevelFilter;
use paths::default_flake_path_owned;
pub use paths::{DEFAULT_DARWIN_FLAKE_PATH, DEFAULT_FLAKE_PATH, config_path, default_flake_path};
pub use save::save_to;
use serde::{Deserialize, Serialize};
pub use switches::{Enabled, Interval, OutOfRange};
pub use theme::desktop_theme_name;
pub use tray::{Report, Tray, tray_lock_path, tray_running};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub general: General,
    #[serde(default)]
    pub nix: Nix,
    #[serde(default)]
    pub layout: LayoutConfig,
    #[serde(default)]
    pub tray: Tray,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct General {
    #[serde(default)]
    pub highlight_theme: String,
    #[serde(default = "default_log_level", with = "level")]
    pub log_level: LevelFilter,
    #[serde(default)]
    pub blur: BlurMode,
    #[serde(default = "default_true")]
    pub auto_commit: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            highlight_theme: String::new(),
            log_level: default_log_level(),
            blur: BlurMode::default(),
            auto_commit: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nix {
    #[serde(default = "default_flake_path_owned")]
    pub flake_path: String,
    #[serde(default)]
    pub host: Option<HostName>,
    #[serde(default)]
    pub managed_path: Option<String>,
}

impl Default for Nix {
    fn default() -> Self {
        Self {
            flake_path: default_flake_path_owned(),
            host: None,
            managed_path: None,
        }
    }
}

impl Config {
    pub fn save(&self) -> Result<(), ConfigError> {
        save_to(self, &config_path()?)
    }
}

const fn default_log_level() -> LevelFilter {
    LevelFilter::Info
}

const fn default_true() -> bool {
    true
}

#[cfg(test)]
mod tests;
