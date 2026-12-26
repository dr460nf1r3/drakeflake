use drakeflake_exec::Context;
use serde::Deserialize;
use serde::de::DeserializeOwned;

use crate::error::UnitsError;
use crate::manager::Manager;
use crate::name::UnitName;

/// systemd waits before it starts such a unit again.
pub const RETRYING: &str = "auto-restart";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    All,
    Running,
    Failed,
}

/// A unit that systemd has loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unit {
    pub name: UnitName,
    pub active: String,
    pub sub: String,
    pub description: String,
}

#[derive(Deserialize)]
struct RawUnit {
    unit: String,
    active: String,
    sub: String,
    description: String,
}

#[derive(Deserialize)]
struct RawFile {
    unit_file: String,
}

impl Which {
    const fn arg(self) -> &'static str {
        match self {
            Self::All => "--all",
            Self::Running => "--state=active,activating",
            Self::Failed => "--state=failed",
        }
    }
}

impl Unit {
    /// A unit that crashes again and again is `failed` only once systemd gives up.
    #[must_use = "only reads the state"]
    pub fn is_failing(&self) -> bool {
        self.active == "failed" || self.sub == RETRYING
    }
}

/// A name that systemd itself would not accept is left out.
pub fn list(exec: &Context, manager: Manager, which: Which) -> Result<Vec<Unit>, UnitsError> {
    let raw: Vec<RawUnit> = read(exec, manager, ["list-units", which.arg()])?;

    Ok(raw
        .into_iter()
        .filter_map(|unit| {
            Some(Unit {
                name: unit.unit.parse().ok()?,
                active: unit.active,
                sub: unit.sub,
                description: unit.description,
            })
        })
        .collect())
}

/// The units that have a file, also those that never ran.
pub fn installed(exec: &Context, manager: Manager) -> Result<Vec<UnitName>, UnitsError> {
    let raw: Vec<RawFile> = read(exec, manager, ["list-unit-files", "--full"])?;

    Ok(raw
        .into_iter()
        .filter_map(|file| file.unit_file.parse().ok())
        .filter(|unit: &UnitName| !unit.is_template())
        .collect())
}

fn read<T>(exec: &Context, manager: Manager, args: [&str; 2]) -> Result<T, UnitsError>
where
    T: DeserializeOwned,
{
    let answer = manager.ask(
        exec,
        args.into_iter().chain(["--output=json", "--no-pager"]),
    )?;

    serde_json::from_str(answer.stdout()).map_err(UnitsError::Unreadable)
}

#[cfg(test)]
mod tests;
