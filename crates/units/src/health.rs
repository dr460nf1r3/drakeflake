use std::collections::{BTreeMap, BTreeSet};

use drakeflake_exec::Context;

use crate::error::UnitsError;
use crate::list::RETRYING;
use crate::manager::Manager;
use crate::name::UnitName;
use crate::show::properties;

const PROPERTIES: &str = "--property=Id,ActiveState,SubState,Result,NRestarts";

/// Which units are in trouble at one moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Health {
    failed: BTreeSet<UnitName>,
    /// How often systemd started a unit again on its own. Only those above zero.
    restarts: BTreeMap<UnitName, u32>,
}

impl Health {
    pub fn read(exec: &Context, manager: Manager) -> Result<Self, UnitsError> {
        let answer = manager.ask(exec, ["show", PROPERTIES, "--", "*"])?;

        Ok(Self::parse(answer.stdout()))
    }

    /// The units that fail now and did not `before` a switch. A unit runs between two crashes, so
    /// a count that rose since the `end` of the switch tells of a loop too.
    #[must_use = "only compares the moments"]
    pub fn new_failures(&self, before: &Self, end: &Self) -> Vec<UnitName> {
        let loops = self.restarts.iter().filter(|(unit, count)| {
            !before.restarts.contains_key(*unit)
                && end.restarts.get(*unit).is_none_or(|old| old < *count)
        });

        let found: BTreeSet<&UnitName> = loops
            .map(|(unit, _)| unit)
            .chain(self.failed.difference(&before.failed))
            .collect();

        found.into_iter().cloned().collect()
    }

    fn parse(output: &str) -> Self {
        let mut health = Self::default();

        for block in output.split("\n\n") {
            let found = properties(block);
            let text = |key: &str| found.get(key).copied().unwrap_or_default();

            let Ok(unit) = text("Id").parse::<UnitName>() else {
                continue;
            };

            let is_retrying = text("SubState") == RETRYING && text("Result") != "success";

            if let Ok(count @ 1..) = text("NRestarts").parse() {
                health.restarts.insert(unit.clone(), count);
            }

            if text("ActiveState") == "failed" || is_retrying {
                health.failed.insert(unit);
            }
        }

        health
    }
}

#[cfg(test)]
mod tests;
