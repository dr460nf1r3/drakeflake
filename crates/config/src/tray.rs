use std::path::PathBuf;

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
    WatchFlake,
}

impl Report {
    const ALL: [Self; 6] = [
        Self::Updates,
        Self::Restart,
        Self::FailedServices,
        Self::LowSpace,
        Self::Staged,
        Self::WatchFlake,
    ];

    #[must_use = "only names the report"]
    const fn key(self) -> &'static str {
        match self {
            Self::Updates => "updates",
            Self::Restart => "restart",
            Self::FailedServices => "failed_services",
            Self::LowSpace => "low_space",
            Self::Staged => "staged",
            Self::WatchFlake => "watch_flake",
        }
    }

    #[must_use = "only looks the key up"]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|report| report.key() == key)
    }
}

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
    pub watch_flake: bool,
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
            watch_flake: false,
        }
    }
}

impl Tray {
    pub(crate) const CHECK_HOURS: std::ops::RangeInclusive<u32> = 1..=168;
    pub(crate) const HEALTH_MINUTES: std::ops::RangeInclusive<u32> = 1..=60;

    /// A hand-edited file may say anything, so the value is clamped.
    #[must_use = "the check interval is only useful for scheduling"]
    pub fn check_every(&self) -> std::time::Duration {
        let hours = self
            .check_hours
            .clamp(*Self::CHECK_HOURS.start(), *Self::CHECK_HOURS.end());

        std::time::Duration::from_hours(u64::from(hours))
    }

    #[must_use = "the health interval is only useful for scheduling"]
    pub fn health_every(&self) -> std::time::Duration {
        let minutes = self
            .health_minutes
            .clamp(*Self::HEALTH_MINUTES.start(), *Self::HEALTH_MINUTES.end());

        std::time::Duration::from_mins(u64::from(minutes))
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
            Report::WatchFlake => &mut self.watch_flake,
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

/// A shared probe, so a tray starting at the same moment can still take the lock after a retry.
pub fn lock_held(path: &std::path::Path) -> bool {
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
