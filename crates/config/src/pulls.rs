use core::ops::RangeInclusive;
use core::str::FromStr;
use core::time::Duration;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// GitHub answers 60 requests an hour without a login, so a shorter interval helps nobody.
const MINUTES: RangeInclusive<u32> = 15..=1440;

/// Who checks the tracked pull requests without being asked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PullCheck {
    Off,
    App,
    #[default]
    AppTray,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum BadPullSetting {
    #[error("unknown pull request check")]
    Check,
    #[error("check_minutes must be between {} and {}", MINUTES.start(), MINUTES.end())]
    Minutes,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PullRequests {
    pub check: PullCheck,
    pub check_minutes: u32,
    /// Requests use the token of the GitHub CLI.
    pub github_login: bool,
}

impl Default for PullRequests {
    fn default() -> Self {
        Self {
            check: PullCheck::default(),
            check_minutes: 60,
            github_login: false,
        }
    }
}

impl PullRequests {
    /// A hand-edited file may say anything, so the value is clamped.
    #[must_use = "the interval is only useful for scheduling"]
    pub fn every(&self) -> Duration {
        let minutes = self.check_minutes.clamp(*MINUTES.start(), *MINUTES.end());

        Duration::from_mins(u64::from(minutes))
    }

    pub fn set_minutes(&mut self, minutes: u32) -> Result<(), BadPullSetting> {
        if !MINUTES.contains(&minutes) {
            return Err(BadPullSetting::Minutes);
        }

        self.check_minutes = minutes;
        Ok(())
    }
}

impl FromStr for PullCheck {
    type Err = BadPullSetting;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "off" => Ok(Self::Off),
            "app" => Ok(Self::App),
            "app_tray" => Ok(Self::AppTray),
            _ => Err(BadPullSetting::Check),
        }
    }
}

#[cfg(test)]
mod tests;
