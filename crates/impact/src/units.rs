//! What a switch does to the units, estimated from the unit files of both systems and the active units.
//! Only root can ask NixOS itself.

use core::time::Duration;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use drakeflake_exec::Context;
use drakeflake_fleet::{UnitChanges, UnitName};

const UNITS: &str = "etc/systemd/system";
const KINDS: [&str; 4] = ["service", "socket", "timer", "path"];

const TIMEOUT: Duration = Duration::from_secs(10);

struct Units {
    /// Each with the text of its file and drop-ins.
    found: BTreeMap<UnitName, String>,
    /// Units that a target or another unit pulls in.
    wanted: BTreeSet<UnitName>,
}

impl Units {
    fn read(system: &Path) -> Self {
        let mut units = Self {
            found: BTreeMap::new(),
            wanted: BTreeSet::new(),
        };

        for entry in fs::read_dir(system.join(UNITS))
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = entry.path();
            let kind = path.extension().and_then(|kind| kind.to_str());

            if kind.is_some_and(|kind| ["wants", "requires"].contains(&kind)) {
                units.wanted.extend(names_in(&path));
                continue;
            }

            if kind.is_some_and(|kind| KINDS.contains(&kind))
                && let Some(name) = path.file_name().and_then(|name| name.to_str())
                && !name.contains("@.")
                && let Ok(unit) = name.parse()
                && let Some(read) = read_unit(&path)
            {
                units.found.insert(unit, read);
            }
        }

        units
    }
}

fn is_one_of(unit: &str, key: &str, values: &[&str]) -> bool {
    unit.lines()
        .filter_map(|line| line.split_once('='))
        .rfind(|(name, _)| name.trim() == key)
        .is_some_and(|(_, value)| values.contains(&value.trim()))
}

fn is_on(unit: &str, key: &str) -> bool {
    is_one_of(unit, key, &["true", "yes", "1", "on"])
}

/// Such a unit has ended long before the switch, so NixOS does not run it again.
fn has_ended(unit: &str) -> bool {
    is_one_of(unit, "Type", &["oneshot"]) && !is_on(unit, "RemainAfterExit")
}

fn stays(unit: &str) -> bool {
    is_one_of(unit, "X-RestartIfChanged", &["false"])
        || is_on(unit, "RefuseManualStop")
        || is_on(unit, "X-OnlyManualStart")
}

fn names_in(folder: &Path) -> impl Iterator<Item = UnitName> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
}

/// `None` for a masked unit, which is a link to `/dev/null`.
fn read_unit(path: &Path) -> Option<String> {
    let mut text = fs::read_to_string(path)
        .ok()
        .filter(|text| !text.is_empty())?;

    let mut drop_ins: Vec<_> = fs::read_dir(format!("{}.d", path.display()))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect();

    drop_ins.sort_unstable();

    for drop_in in drop_ins {
        text.push('\n');
        text.push_str(&fs::read_to_string(drop_in).unwrap_or_default());
    }

    Some(text)
}

/// The units NixOS would look at in a switch now. `None` when systemd does not say.
pub fn active(exec: &Context) -> Option<BTreeSet<UnitName>> {
    let args = [
        "list-units",
        "--state=active,activating",
        "--plain",
        "--no-legend",
        "--no-pager",
    ];

    let listed = exec
        .probe("systemctl", args, TIMEOUT)
        .ok()
        .filter(|captured| captured.success() && captured.raw_stdout().is_none())?;

    let units = listed.stdout().lines();
    Some(
        units
            .filter_map(|line| line.split_whitespace().next()?.parse().ok())
            .collect(),
    )
}

/// Without `active`, every unit of the running system counts as running.
pub fn changes(before: &Path, after: &Path, active: Option<&BTreeSet<UnitName>>) -> UnitChanges {
    let (old, new) = (Units::read(before), Units::read(after));
    let is_idle = |name: &UnitName| active.is_some_and(|active| !active.contains(name));
    let mut changes = UnitChanges::default();

    for (name, unit) in &new.found {
        let list = match old.found.get(name) {
            Some(known) if known == unit || has_ended(unit) || is_idle(name) => continue,
            Some(_) if is_on(unit, "X-ReloadIfChanged") => &mut changes.reload,
            Some(_) if stays(unit) => &mut changes.kept,
            Some(_) => &mut changes.restart,
            None if new.wanted.contains(name) => &mut changes.start,
            None => continue,
        };

        list.push(name.clone());
    }

    changes.stop = old
        .found
        .into_iter()
        .filter(|(name, unit)| !new.found.contains_key(name) && !has_ended(unit) && !is_idle(name))
        .map(|(name, _)| name)
        .collect();

    changes
}

#[cfg(test)]
mod tests;
