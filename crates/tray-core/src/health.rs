//! Runs every minute, so each check stays cheap: file reads, one `statvfs` or one `systemctl` call.

mod generations;
mod started;

use std::path::Path;
use std::time::SystemTime;

use drakeflake_closure::{OlderStart, SYSTEM_PROFILE};
use drakeflake_config::Systems;
use drakeflake_exec::Context;
use drakeflake_file::StagedChanges;
use drakeflake_open::Section;
use drakeflake_units::{Manager, Which, list};
use generations::old_generations;

const CURRENT_SYSTEM: &str = "/run/current-system";
const GIB: u64 = 1024 * 1024 * 1024;
const LOW_SPACE: u64 = 5 * GIB;
const BOOT_PARTS: [&str; 3] = ["kernel", "initrd", "kernel-modules"];

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Health {
    pub restart_needed: bool,
    pub staged: usize,
    pub failed_units: Vec<String>,
    pub low_space: Option<u64>,
    pub changed_elsewhere: bool,
    pub older_start: Option<OlderStart>,
    pub old_generations: usize,
}

impl Health {
    #[must_use = "this only reads the findings, the tray shows them"]
    pub fn read(reports: drakeflake_config::Tray, exec: &Context) -> Self {
        let older_start = OlderStart::read(Path::new("/"));

        let space = reports
            .low_space
            .then(|| rustix::fs::statvfs("/nix/store"))
            .and_then(|stat| {
                stat.inspect_err(|err| drakeflake_log::warn!("free space not checked: {err}"))
                    .ok()
            })
            .map(|stat| {
                (
                    stat.f_bavail.saturating_mul(stat.f_frsize),
                    stat.f_blocks.saturating_mul(stat.f_frsize),
                )
            });

        Self {
            restart_needed: reports.restart
                && restart_needed(Path::new("/run/booted-system"), Path::new(CURRENT_SYSTEM)),
            staged: if reports.staged {
                drakeflake_file::staged_dir()
                    .inspect_err(|err| drakeflake_log::warn!("staged edits not counted: {err}"))
                    .map_or(0, |dir| staged_edits(&dir))
            } else {
                0
            },
            // Without a system made by Nix, its services are the matter of another system.
            failed_units: if reports.failed_services && Path::new(CURRENT_SYSTEM).exists() {
                failed_units(exec)
            } else {
                Vec::new()
            },
            low_space: space.and_then(|(free, total)| is_low(free, total).then_some(free)),
            // The start of an older generation is no change by another program.
            changed_elsewhere: older_start.is_none()
                && reports.new_generation
                && Systems::read().is_news()
                && !drakeflake_config::app_busy(),
            older_start: older_start.filter(|_| reports.older_start),
            old_generations: if reports.old_generations {
                old_generations(Path::new(SYSTEM_PROFILE), SystemTime::now())
            } else {
                0
            },
        }
    }

    #[must_use = "this only builds the notes"]
    pub fn notes(&self) -> Vec<String> {
        self.findings().into_iter().map(|(note, _)| note).collect()
    }

    /// Each note with the page that helps with it.
    pub(crate) fn findings(&self) -> Vec<(String, Section)> {
        let mut found = Vec::new();

        if self.restart_needed {
            let note = "Restart to finish the update (new kernel)".to_owned();
            found.push((note, Section::Generations));
        }

        if !self.failed_units.is_empty() {
            let note = format!("Failed services: {}", self.failed_units.join(", "));
            found.push((note, Section::Services));
        }

        if let Some(free) = self.low_space {
            let note = format!("Low disk space: {} free for Nix", gib(free));
            found.push((note, Section::Cleanup));
        }

        if self.changed_elsewhere {
            let note = "The system was changed outside DrakeFlake".to_owned();
            found.push((note, Section::Generations));
        }

        if let Some(start) = &self.older_start {
            found.push((started::note(start), Section::Generations));
        }

        if self.old_generations > 0 {
            let note = format!("{} old generations can be cleaned up", self.old_generations);
            found.push((note, Section::Cleanup));
        }

        let staged = match self.staged {
            0 => None,
            1 => Some("1 change staged in DrakeFlake, not applied".to_owned()),
            count => Some(format!("{count} changes staged in DrakeFlake, not applied")),
        };

        found.extend(staged.map(|note| (note, Section::Changes)));
        found
    }

    #[must_use = "this only tells whether a finding wants attention"]
    pub const fn needs_attention(&self) -> bool {
        self.restart_needed || !self.failed_units.is_empty() || self.low_space.is_some()
    }
}

pub fn report_health(before: &Health, now: &Health, notify: impl Fn(&str, &str)) {
    if now.restart_needed && !before.restart_needed {
        notify(
            "Restart needed",
            "The system was switched to a new kernel. Restart to finish the update.",
        );
    }

    let new_failures: Vec<&str> = now
        .failed_units
        .iter()
        .filter(|unit| !before.failed_units.contains(unit))
        .map(String::as_str)
        .collect();

    if !new_failures.is_empty() {
        notify(
            "Services failed",
            &format!(
                "{} failed. Open DrakeFlake → Services for the reason.",
                new_failures.join(", ")
            ),
        );
    }

    if let (Some(free), None) = (now.low_space, before.low_space) {
        notify(
            "Low disk space",
            &format!(
                "Only {} free for the Nix store. Open DrakeFlake → Cleanup to free space.",
                gib(free)
            ),
        );
    }

    if now.changed_elsewhere && !before.changed_elsewhere {
        notify(
            "The system was changed",
            "Another program switched this machine to a new system. Open DrakeFlake → Generations to see it.",
        );
    }

    if let Some(start) = &now.older_start
        && before.older_start != now.older_start
    {
        started::ask_once(start, &notify);
    }
}

#[must_use = "this only compares the two systems"]
pub fn restart_needed(booted: &Path, current: &Path) -> bool {
    BOOT_PARTS.iter().any(|part| {
        match (
            booted.join(part).canonicalize(),
            current.join(part).canonicalize(),
        ) {
            (Ok(booted), Ok(current)) => booted != current,
            (Err(err), _) | (_, Err(err)) => {
                drakeflake_log::debug!("{part} not compared for a restart: {err}");
                false
            }
        }
    })
}

#[must_use = "this only counts the files"]
pub fn staged_edits(dir: &Path) -> usize {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return 0,
        Err(err) => {
            drakeflake_log::warn!("staged edits not counted: {}: {err}", dir.display());
            return 0;
        }
    };

    entries
        .filter_map(|entry| {
            entry
                .inspect_err(|err| drakeflake_log::warn!("staged edits skipped: {err}"))
                .ok()
        })
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .filter_map(|path| {
            StagedChanges::load(&path)
                .inspect_err(|err| {
                    drakeflake_log::warn!("staged edits in {} not counted: {err}", path.display());
                })
                .ok()
                .flatten()
        })
        .map(|changes| changes.len())
        .sum()
}

fn failed_units(exec: &Context) -> Vec<String> {
    if !cfg!(target_os = "linux") {
        return Vec::new();
    }

    list(exec, Manager::System, Which::Failed)
        .inspect_err(|error| drakeflake_log::debug!("failed services not read: {error}"))
        .unwrap_or_default()
        .into_iter()
        .map(|unit| unit.name.to_string())
        .filter(|name| name.ends_with(".service"))
        .collect()
}

#[must_use = "this only compares the sizes"]
pub const fn is_low(free: u64, total: u64) -> bool {
    free < LOW_SPACE || free < total / 10
}

fn gib(bytes: u64) -> String {
    let tenths = bytes.saturating_mul(10) / GIB;
    format!("{}.{} GiB", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests;
