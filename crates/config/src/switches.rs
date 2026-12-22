use core::fmt;
use core::ops::RangeInclusive;
use core::str::FromStr;

use crate::Tray;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enabled {
    On,
    Off,
}

impl From<bool> for Enabled {
    fn from(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interval {
    CheckHours,
    HealthMinutes,
}

impl Interval {
    const ALL: [Self; 2] = [Self::CheckHours, Self::HealthMinutes];

    #[must_use = "only names the interval"]
    const fn key(self) -> &'static str {
        match self {
            Self::CheckHours => "check_hours",
            Self::HealthMinutes => "health_minutes",
        }
    }

    #[must_use = "only reads the allowed values"]
    pub const fn range(self) -> RangeInclusive<u32> {
        match self {
            Self::CheckHours => Tray::CHECK_HOURS,
            Self::HealthMinutes => Tray::HEALTH_MINUTES,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownInterval;

impl FromStr for Interval {
    type Err = UnknownInterval;

    fn from_str(key: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|interval| interval.key() == key)
            .ok_or(UnknownInterval)
    }
}

impl fmt::Display for UnknownInterval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown tray interval")
    }
}

impl core::error::Error for UnknownInterval {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutOfRange {
    pub interval: Interval,
    pub value: u32,
}

impl fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} is not allowed for {}",
            self.value,
            self.interval.key()
        )
    }
}

impl core::error::Error for OutOfRange {}

#[cfg(test)]
mod tests;
