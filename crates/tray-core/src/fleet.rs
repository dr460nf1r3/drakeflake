//! The tray's own fleet check with `status_refresh = app_tray`, kept apart per flake folder.

mod check;

use std::collections::BTreeMap;
use std::path::Path;

pub use check::{Checked, Sources, check_flake};
use drakeflake_evaluate::FleetProblem;
use drakeflake_flake::{Nix, Target};
use drakeflake_fleet::Alerts;

/// Not the app's file, since both may write theirs at the same moment.
const SSH_CONFIG_FILE: &str = "fleet-ssh-tray.conf";
/// A notification lists this many nodes, and the menu as many per flake.
const SHOWN_NODES: usize = 6;

/// Each checked flake folder with what its check returned.
pub type Round = BTreeMap<String, Result<Checked, FleetProblem>>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FlakeFleet {
    pub nodes: usize,
    /// From the last check that read the nodes. Kept while later checks fail, so a check that
    /// works again does not repeat them.
    pub alerts: Alerts,
    pub failure: Option<String>,
}

/// By flake folder. A folder whose Tray checks switch is off has no entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FleetState(BTreeMap<String, FlakeFleet>);

impl FleetState {
    /// The state after `round`. Folders the round did not check are dropped.
    #[must_use = "this only builds the state"]
    pub fn after(&self, round: Round) -> Self {
        let flakes = round
            .into_iter()
            .map(|(folder, result)| {
                let flake = match result {
                    Ok(Checked { nodes, alerts }) => FlakeFleet {
                        nodes,
                        alerts,
                        failure: None,
                    },
                    Err(problem) => FlakeFleet {
                        failure: Some(problem.to_string()),
                        ..self.0.get(&folder).cloned().unwrap_or_default()
                    },
                };

                (folder, flake)
            })
            .collect();

        Self(flakes)
    }

    #[must_use = "this only reads the state"]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[must_use = "this only tells whether the tray should ask for attention"]
    pub fn needs_attention(&self) -> bool {
        self.0
            .values()
            .any(|flake| flake.failure.is_some() || !flake.alerts.is_empty())
    }

    pub(crate) fn flakes(&self) -> impl Iterator<Item = (&str, &FlakeFleet)> {
        self.0
            .iter()
            .map(|(folder, flake)| (folder.as_str(), flake))
    }

    /// Lines for the tooltip, each starting with the flake's folder name.
    #[must_use = "this only builds the notes"]
    pub fn notes(&self) -> Vec<String> {
        self.0
            .iter()
            .flat_map(|(folder, flake)| {
                let name = flake_name(folder);
                let failure = flake
                    .failure
                    .iter()
                    .map(move |failure| format!("Fleet {name}: not checked: {failure}"));

                let nodes = shown(flake.alerts.lines(), flake.alerts.node_count())
                    .map(move |line| format!("Fleet {name}: {line}"));

                failure.chain(nodes).collect::<Vec<_>>()
            })
            .collect()
    }

    /// The lines of `--check-once`, and whether a flake could not be checked.
    #[must_use = "this only builds the lines"]
    pub fn once_lines(&self) -> (Vec<String>, bool) {
        let mut lines = Vec::new();

        for (folder, flake) in &self.0 {
            let name = flake_name(folder);

            match &flake.failure {
                Some(failure) => lines.push(format!("fleet {name}: error: {failure}")),
                None if flake.alerts.is_empty() => {
                    lines.push(format!("fleet {name}: {} nodes, no problems", flake.nodes));
                }
                None => lines.extend(
                    flake
                        .alerts
                        .lines()
                        .map(|line| format!("fleet {name}: {line}")),
                ),
            }
        }

        let failed = self.0.values().any(|flake| flake.failure.is_some());

        (lines, failed)
    }
}

/// One notification per flake with news: a new failure of the check, or nodes with new findings.
/// Nothing is sent for an unchanged state or for a finding that went away.
pub fn report_fleet(before: &FleetState, now: &FleetState, notify: impl Fn(&str, &str)) {
    for (folder, flake) in &now.0 {
        let name = flake_name(folder);
        let known = before.0.get(folder);

        if let Some(failure) = &flake.failure
            && known.and_then(|known| known.failure.as_ref()) != Some(failure)
        {
            notify(&format!("Fleet {name} not checked"), failure);
        }

        let new = known.map_or_else(
            || flake.alerts.clone(),
            |known| flake.alerts.new_since(&known.alerts),
        );

        if !new.is_empty() {
            let summary = match new.node_count() {
                1 => format!("Fleet {name}: 1 node needs attention"),
                count => format!("Fleet {name}: {count} nodes need attention"),
            };

            let body: Vec<String> = shown(new.lines(), new.node_count()).collect();

            notify(&summary, &body.join("\n"));
        }
    }
}

/// Checks the flakes one after the other, so two hives never run colmena at the same time.
#[must_use = "the round is the only result"]
pub fn check_round(nix: &Nix, settings: &drakeflake_config::Fleet) -> Round {
    let cache_root = drakeflake_evaluate::cache::user_root();
    let ssh_config =
        drakeflake_evaluate::write_ssh_config(SSH_CONFIG_FILE, settings.status_timeout());

    let locate = |run: &Nix, dir: &Path| check::locate_colmena(run, dir, settings.colmena_source);
    let fingerprint = |run: &Nix, target: &Target| {
        drakeflake_flake::fingerprint(run, target)
            .inspect_err(|error| {
                drakeflake_log::warn!("checking the fleet without the cached systems: {error}");
            })
            .ok()
    };

    let sources = Sources {
        cache_root: cache_root.as_deref(),
        settings,
        ssh_config: ssh_config.as_deref(),
        locate: &locate,
        fingerprint: &fingerprint,
    };

    settings
        .tray_flakes()
        .map(|folder| {
            drakeflake_log::debug!("checking the fleet of {folder}");
            let result = check_flake(nix, folder, &sources).inspect_err(|problem| {
                drakeflake_log::warn!("fleet of {folder} not checked: {problem}");
            });

            (folder.to_owned(), result)
        })
        .collect()
}

/// The folder's last part, which tells two flakes apart in a notification.
pub fn flake_name(folder: &str) -> &str {
    Path::new(folder)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(folder)
}

pub fn shown(lines: impl Iterator<Item = String>, count: usize) -> impl Iterator<Item = String> {
    let more = count.saturating_sub(SHOWN_NODES);

    lines
        .take(SHOWN_NODES)
        .chain((more > 0).then(|| format!("and {more} more")))
}

#[cfg(test)]
mod tests;
