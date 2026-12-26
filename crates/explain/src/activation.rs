use crate::{Cause, UnitScope};

/// `switch-to-configuration` says this last. The new system runs by then.
pub fn recognise(lines: &[String]) -> Option<Cause> {
    lines.iter().rev().find_map(|line| {
        let line = line.strip_prefix("warning: ").unwrap_or(line);

        let (names, scope) = line
            .strip_prefix("the following units failed: ")
            .map(|names| (names, UnitScope::System))
            .or_else(|| {
                let names = line.strip_prefix("the following user units failed: ")?;
                Some((names, UnitScope::User))
            })?;

        Some(Cause::UnitsFailed {
            units: names
                .split(", ")
                .map(|name| name.trim().to_owned())
                .collect(),
            scope,
        })
    })
}
