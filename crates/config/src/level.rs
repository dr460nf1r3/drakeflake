//! The file keeps lowercase level names, whatever the type in memory.

use core::str::FromStr as _;

use log::LevelFilter;
use serde::{Deserialize as _, Deserializer, Serializer};

/// Also takes `warning`, which older files and people write.
#[must_use = "only parses the name"]
pub fn parse_log_level(name: &str) -> Option<LevelFilter> {
    let name = name.trim();

    if name.eq_ignore_ascii_case("warning") {
        return Some(LevelFilter::Warn);
    }

    LevelFilter::from_str(name).ok()
}

#[must_use = "only names the level"]
pub const fn log_level_name(level: LevelFilter) -> &'static str {
    match level {
        LevelFilter::Off => "off",
        LevelFilter::Error => "error",
        LevelFilter::Warn => "warn",
        LevelFilter::Info => "info",
        LevelFilter::Debug => "debug",
        LevelFilter::Trace => "trace",
    }
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's `with` passes a reference"
)]
pub fn serialize<S>(level: &LevelFilter, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(log_level_name(*level))
}

/// An unknown name falls back to the default instead of failing the whole file.
pub fn deserialize<'de, D>(deserializer: D) -> Result<LevelFilter, D::Error>
where
    D: Deserializer<'de>,
{
    let name = String::deserialize(deserializer)?;

    Ok(parse_log_level(&name).unwrap_or_else(|| {
        log::warn!("unknown log level {name:?} in config.toml, using info");
        LevelFilter::Info
    }))
}

#[cfg(test)]
mod tests;
