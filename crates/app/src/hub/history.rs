use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use drakeflake_render::SpecialisationName;
use drakeflake_state::ManagedState;
use serde::Serialize;

use super::customise::{customised, recustomised};
use super::listing::readable;
use super::pins;

/// Backup names carry the save time as seconds since the epoch, at least this many
/// digits, which sets it apart from the sequence number.
const MIN_SECONDS_DIGITS: usize = 9;

#[derive(Debug, Serialize)]
pub struct HistoryEntry {
    #[serde(serialize_with = "super::qml_path::lossy")]
    pub file: PathBuf,
    #[serde(serialize_with = "super::qml_path::or_zero")]
    pub saved: Option<u64>,
    pub options: usize,
    pub packages: usize,
    pub changes: Vec<String>,
}

#[must_use = "only reads the backups, nothing is restored"]
pub(super) fn list_history(entry: &Path, current: &ManagedState) -> Vec<HistoryEntry> {
    drakeflake_file::backup_dir_for(entry).map_or_else(
        |err| {
            log::warn!("no history for {}: {err}", entry.display());
            Vec::new()
        },
        |dir| list_backups(&dir, entry, current),
    )
}

fn list_backups(dir: &Path, entry: &Path, current: &ManagedState) -> Vec<HistoryEntry> {
    let files = match std::fs::read_dir(dir) {
        Ok(files) => files,
        Err(err) => {
            if err.kind() == ErrorKind::NotFound {
                log::debug!("no history for {} yet", entry.display());
            } else {
                log::warn!("cannot list the history in {}: {err}", dir.display());
            }

            return Vec::new();
        }
    };

    let mut entries: Vec<HistoryEntry> = readable(files, dir)
        .map(|file| file.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "bak"))
        .filter_map(|path| {
            let state = read_backup(&path)?;

            Some(HistoryEntry {
                saved: saved_at(&path),
                options: state.option_count(),
                packages: state.package_count(),
                changes: differences(current, &state),
                file: path,
            })
        })
        .collect();

    entries.sort_by_key(|earlier| core::cmp::Reverse(earlier.saved));
    log::debug!("history of {}: {} entries", entry.display(), entries.len());
    entries
}

fn read_backup(path: &Path) -> Option<ManagedState> {
    let text = std::fs::read_to_string(path)
        .inspect_err(|err| log::warn!("cannot read backup {}: {err}", path.display()))
        .ok()?;

    match ManagedState::parse(&text) {
        Ok(Some(state)) => Some(state),
        Ok(None) => {
            log::debug!("backup {} has no state line", path.display());
            None
        }
        Err(err) => {
            log::warn!("cannot parse backup {}: {err}", path.display());
            None
        }
    }
}

fn saved_at(path: &Path) -> Option<u64> {
    path.file_name()?
        .to_string_lossy()
        .split('.')
        .find(|part| part.len() >= MIN_SECONDS_DIGITS && part.chars().all(|ch| ch.is_ascii_digit()))
        .and_then(|seconds| seconds.parse().ok())
}

fn differences(current: &ManagedState, earlier: &ManagedState) -> Vec<String> {
    let mut lines = Vec::new();

    for (name, option) in &earlier.options {
        match current.options.get(name) {
            None => lines.push(format!("{name} = {}", option.input)),
            Some(now) if now.input != option.input => {
                lines.push(format!("{name}: {} → {}", now.input, option.input));
            }
            Some(_) => {}
        }
    }

    for name in current.options.keys() {
        if !earlier.options.contains_key(name) {
            lines.push(format!("{name}: no longer set"));
        }
    }

    for attr in earlier.packages.difference(&current.packages) {
        lines.push(format!("+ package {attr}"));
    }

    for attr in current.packages.difference(&earlier.packages) {
        lines.push(format!("− package {attr}"));
    }

    let before = &pins::taken(current) | &customised(current);
    let after = &pins::taken(earlier) | &customised(earlier);
    lines.extend(after.difference(&before).map(|name| format!("+ {name}")));
    lines.extend(before.difference(&after).map(|name| format!("− {name}")));
    lines.extend(
        pins::moved(current, earlier).map(|(label, now, then)| format!("{label}: {now} → {then}")),
    );
    lines.extend(
        recustomised(current, earlier)
            .into_iter()
            .map(|name| format!("{name}: other changes")),
    );
    let specialisations: BTreeSet<&SpecialisationName> = earlier
        .specialisations
        .keys()
        .chain(current.specialisations.keys())
        .collect();

    for name in specialisations {
        let inner = differences(current.of(Some(name)), earlier.of(Some(name)));
        lines.extend(
            inner
                .into_iter()
                .map(|line| format!("specialisation {name}: {line}")),
        );
    }

    lines
}

#[cfg(test)]
mod tests;
