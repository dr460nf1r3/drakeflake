mod bootstrap;
mod deploy;
mod remembered;

use core::fmt;
use core::ops::RangeInclusive;
use core::str::FromStr;
use core::time::Duration;
use std::collections::BTreeSet;

pub use bootstrap::{
    BootstrapBuildOn, BootstrapPhase, FleetBootstrap, HardwareConfig, NodeBootstrap,
};
pub use deploy::{BuildOnTarget, DeployGoal, DeployNixOption, Evaluator, FleetDeploy};
pub use remembered::{FlakeDeploy, NodeDeploy};
use serde::{Deserialize, Serialize};

use crate::switches::Enabled;

/// When the Fleet page checks its nodes on its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatusRefresh {
    Off,
    Page,
    #[default]
    App,
    /// As `App`, and the tray checks the flakes in [`Fleet::tray_checks`] on the same interval.
    AppTray,
}

/// Where colmena or nixos-anywhere comes from. `DRAKEFLAKE_COLMENA` and `DRAKEFLAKE_NIXOS_ANYWHERE`
/// override it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgramSource {
    #[default]
    Path,
    /// The package of the flake input named after the program, built on first use.
    FlakeInput,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownChoice;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FleetNumber {
    StatusMinutes,
    StatusTimeout,
    HealthTimeout,
    LogLines,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FleetOutOfRange {
    pub number: FleetNumber,
    pub value: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fleet {
    pub status_refresh: StatusRefresh,
    pub status_minutes: u32,
    /// Seconds per node.
    pub status_timeout: u32,
    /// Seconds the check after a deploy waits for a node that is offline or still starting.
    pub health_timeout: u32,
    /// Journal lines a unit log shows.
    pub log_lines: u32,
    pub colmena_source: ProgramSource,
    pub nixos_anywhere_source: ProgramSource,
    /// Flake folders whose hive the tray checks with `app_tray`, in the form the remembered deploy
    /// options use as their key.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub tray_checks: BTreeSet<String>,
    /// Last, since TOML writes a table after the plain keys.
    pub deploy: FleetDeploy,
    pub bootstrap: FleetBootstrap,
}

impl StatusRefresh {
    const ALL: [Self; 4] = [Self::Off, Self::Page, Self::App, Self::AppTray];

    #[must_use = "only names the choice"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Page => "page",
            Self::App => "app",
            Self::AppTray => "app_tray",
        }
    }
}

impl FromStr for StatusRefresh {
    type Err = UnknownChoice;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|refresh| refresh.as_str() == name)
            .ok_or(UnknownChoice)
    }
}

impl ProgramSource {
    const ALL: [Self; 2] = [Self::Path, Self::FlakeInput];

    #[must_use = "only names the choice"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Path => "path",
            Self::FlakeInput => "flake_input",
        }
    }
}

impl FromStr for ProgramSource {
    type Err = UnknownChoice;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|source| source.as_str() == name)
            .ok_or(UnknownChoice)
    }
}

impl fmt::Display for UnknownChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown fleet setting value")
    }
}

impl core::error::Error for UnknownChoice {}

impl FleetNumber {
    const ALL: [Self; 4] = [
        Self::StatusMinutes,
        Self::StatusTimeout,
        Self::HealthTimeout,
        Self::LogLines,
    ];

    #[must_use = "only names the setting"]
    pub const fn key(self) -> &'static str {
        match self {
            Self::StatusMinutes => "status_minutes",
            Self::StatusTimeout => "status_timeout",
            Self::HealthTimeout => "health_timeout",
            Self::LogLines => "log_lines",
        }
    }

    #[must_use = "only reads the allowed values"]
    pub const fn range(self) -> RangeInclusive<u32> {
        match self {
            Self::StatusMinutes => 1..=1440,
            Self::StatusTimeout => 2..=120,
            Self::HealthTimeout => 10..=1800,
            Self::LogLines => 10..=1000,
        }
    }
}

impl FromStr for FleetNumber {
    type Err = UnknownChoice;

    fn from_str(key: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|number| number.key() == key)
            .ok_or(UnknownChoice)
    }
}

impl fmt::Display for FleetOutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let range = self.number.range();

        write!(
            f,
            "{} must be between {} and {}, not {}",
            self.number.key(),
            range.start(),
            range.end(),
            self.value
        )
    }
}

impl core::error::Error for FleetOutOfRange {}

impl Default for Fleet {
    fn default() -> Self {
        Self {
            status_refresh: StatusRefresh::default(),
            status_minutes: 5,
            status_timeout: 10,
            health_timeout: 120,
            log_lines: 50,
            colmena_source: ProgramSource::default(),
            nixos_anywhere_source: ProgramSource::default(),
            tray_checks: BTreeSet::new(),
            deploy: FleetDeploy::default(),
            bootstrap: FleetBootstrap::default(),
        }
    }
}

impl Fleet {
    /// A hand-edited file may say anything, so the value is clamped.
    #[must_use = "the interval is only useful for scheduling"]
    pub fn status_every(&self) -> Duration {
        Duration::from_mins(u64::from(self.clamped(FleetNumber::StatusMinutes)))
    }

    #[must_use = "the timeout is only useful for a status check"]
    pub fn status_timeout(&self) -> Duration {
        Duration::from_secs(u64::from(self.clamped(FleetNumber::StatusTimeout)))
    }

    #[must_use = "the timeout is only useful for a health check"]
    pub fn health_timeout(&self) -> Duration {
        Duration::from_secs(u64::from(self.clamped(FleetNumber::HealthTimeout)))
    }

    #[must_use = "only reads the setting"]
    pub fn clamped(&self, number: FleetNumber) -> u32 {
        let range = number.range();
        let value = match number {
            FleetNumber::StatusMinutes => self.status_minutes,
            FleetNumber::StatusTimeout => self.status_timeout,
            FleetNumber::HealthTimeout => self.health_timeout,
            FleetNumber::LogLines => self.log_lines,
        };

        value.clamp(*range.start(), *range.end())
    }

    pub fn set_number(&mut self, number: FleetNumber, value: u32) -> Result<(), FleetOutOfRange> {
        if !number.range().contains(&value) {
            return Err(FleetOutOfRange { number, value });
        }

        let field = match number {
            FleetNumber::StatusMinutes => &mut self.status_minutes,
            FleetNumber::StatusTimeout => &mut self.status_timeout,
            FleetNumber::HealthTimeout => &mut self.health_timeout,
            FleetNumber::LogLines => &mut self.log_lines,
        };

        *field = value;

        Ok(())
    }

    /// The flake folders the tray checks now: none unless the refresh is `app_tray`.
    pub fn tray_flakes(&self) -> impl Iterator<Item = &str> {
        self.tray_checks
            .iter()
            .filter(|_| self.status_refresh == StatusRefresh::AppTray)
            .map(String::as_str)
    }

    pub fn set_tray_checks(&mut self, flake: &str, enabled: Enabled) {
        match enabled {
            Enabled::On => self.tray_checks.insert(flake.to_owned()),
            Enabled::Off => self.tray_checks.remove(flake),
        };
    }
}

#[cfg(test)]
mod tests;
