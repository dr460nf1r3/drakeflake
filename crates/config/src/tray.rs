use core::fmt;
use core::str::FromStr;
use std::path::{Path, PathBuf};

use drakeflake_fs::DirsError;
use serde::{Deserialize, Serialize};

use crate::switches::{Enabled, Interval, OutOfRange};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Report {
    Updates,
    Restart,
    FailedServices,
    LowSpace,
    Staged,
    NewGeneration,
    OlderStart,
    OldGenerations,
    Vulnerabilities,
    Upgrade,
    WatchFlake,
    Remote,
}

impl Report {
    const ALL: [Self; 12] = [
        Self::Updates,
        Self::Restart,
        Self::FailedServices,
        Self::LowSpace,
        Self::Staged,
        Self::NewGeneration,
        Self::OlderStart,
        Self::OldGenerations,
        Self::Vulnerabilities,
        Self::Upgrade,
        Self::WatchFlake,
        Self::Remote,
    ];

    #[must_use = "only names the report"]
    const fn key(self) -> &'static str {
        match self {
            Self::Updates => "updates",
            Self::Restart => "restart",
            Self::FailedServices => "failed_services",
            Self::LowSpace => "low_space",
            Self::Staged => "staged",
            Self::NewGeneration => "new_generation",
            Self::OlderStart => "older_start",
            Self::OldGenerations => "old_generations",
            Self::Vulnerabilities => "vulnerabilities",
            Self::Upgrade => "upgrade",
            Self::WatchFlake => "watch_flake",
            Self::Remote => "remote",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownReport;

impl FromStr for Report {
    type Err = UnknownReport;

    fn from_str(key: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|report| report.key() == key)
            .ok_or(UnknownReport)
    }
}

impl fmt::Display for UnknownReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown tray report")
    }
}

impl core::error::Error for UnknownReport {}

#[expect(
    clippy::struct_excessive_bools,
    reason = "one on/off switch per report, as the settings file spells them"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tray {
    pub updates: bool,
    pub check_hours: u32,
    pub health_minutes: u32,
    pub restart: bool,
    pub failed_services: bool,
    pub low_space: bool,
    pub staged: bool,
    pub new_generation: bool,
    pub older_start: bool,
    pub old_generations: bool,
    pub vulnerabilities: bool,
    pub upgrade: bool,
    pub watch_flake: bool,
    /// Fetches the git remote of the flakes.
    pub remote: bool,
}

impl Default for Tray {
    fn default() -> Self {
        Self {
            updates: true,
            check_hours: 6,
            health_minutes: 1,
            restart: true,
            failed_services: true,
            low_space: true,
            staged: true,
            new_generation: true,
            older_start: true,
            old_generations: true,
            vulnerabilities: false,
            upgrade: false,
            watch_flake: false,
            remote: false,
        }
    }
}

impl Tray {
    pub(crate) const CHECK_HOURS: core::ops::RangeInclusive<u32> = 1..=168;
    pub(crate) const HEALTH_MINUTES: core::ops::RangeInclusive<u32> = 1..=60;

    /// A hand-edited file may say anything, so the value is clamped.
    #[must_use = "the check interval is only useful for scheduling"]
    pub fn check_every(&self) -> core::time::Duration {
        core::time::Duration::from_hours(u64::from(self.clamped(Interval::CheckHours)))
    }

    #[must_use = "the health interval is only useful for scheduling"]
    pub fn health_every(&self) -> core::time::Duration {
        core::time::Duration::from_mins(u64::from(self.clamped(Interval::HealthMinutes)))
    }

    fn clamped(&self, interval: Interval) -> u32 {
        let range = interval.range();
        let value = match interval {
            Interval::CheckHours => self.check_hours,
            Interval::HealthMinutes => self.health_minutes,
        };

        value.clamp(*range.start(), *range.end())
    }

    pub fn set_interval(&mut self, interval: Interval, value: u32) -> Result<(), OutOfRange> {
        if !interval.range().contains(&value) {
            return Err(OutOfRange { interval, value });
        }

        let field = match interval {
            Interval::CheckHours => &mut self.check_hours,
            Interval::HealthMinutes => &mut self.health_minutes,
        };

        *field = value;

        Ok(())
    }

    pub const fn set_report(&mut self, report: Report, enabled: Enabled) {
        *self.switch(report) = matches!(enabled, Enabled::On);
    }

    const fn switch(&mut self, report: Report) -> &mut bool {
        match report {
            Report::Updates => &mut self.updates,
            Report::Restart => &mut self.restart,
            Report::FailedServices => &mut self.failed_services,
            Report::LowSpace => &mut self.low_space,
            Report::Staged => &mut self.staged,
            Report::NewGeneration => &mut self.new_generation,
            Report::OlderStart => &mut self.older_start,
            Report::OldGenerations => &mut self.old_generations,
            Report::Vulnerabilities => &mut self.vulnerabilities,
            Report::Upgrade => &mut self.upgrade,
            Report::WatchFlake => &mut self.watch_flake,
            Report::Remote => &mut self.remote,
        }
    }
}

pub fn tray_lock_path() -> Result<PathBuf, DirsError> {
    Ok(drakeflake_fs::runtime_dir()?.join("drakeflake-tray.lock"))
}

#[must_use = "probing the lock has no other effect"]
pub fn tray_running() -> bool {
    tray_lock_path().is_ok_and(|path| lock_held(&path))
}

/// The app holds this lock while a deploy, roll back or install changes fleet nodes.
pub fn fleet_busy_path() -> Result<PathBuf, DirsError> {
    Ok(drakeflake_fs::runtime_dir()?.join("drakeflake-fleet-busy.lock"))
}

/// The tray skips its fleet check meanwhile, since a node that reboots for a deploy is not news.
#[must_use = "probing the lock has no other effect"]
pub fn fleet_busy() -> bool {
    fleet_busy_path().is_ok_and(|path| lock_held(&path))
}

/// A shared probe, so a tray starting at the same moment can still take the lock after a retry.
pub fn lock_held(path: &Path) -> bool {
    std::fs::OpenOptions::new()
        .read(true)
        .open(path)
        .is_ok_and(|file| {
            matches!(
                file.try_lock_shared(),
                Err(std::fs::TryLockError::WouldBlock)
            )
        })
}

#[cfg(test)]
mod tests;
