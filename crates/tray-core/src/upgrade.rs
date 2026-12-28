//! A daily look at what the settings of each target have to change with the newest inputs.

use drakeflake_config::{Config, SavedTarget};
use drakeflake_evaluate::{PreviewError, UpgradeRecord, UpgradeRecordFile, newest_notices};
use drakeflake_exec::unix_now;
use drakeflake_flake::Nix;

use crate::evaluate::{lower_priority, resolve_target};
use crate::pulls::Ask;
use crate::run::daily::{Checked, DAY};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outdated {
    /// `None` with a single target.
    pub target: Option<String>,
    pub settings: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Upgrade(pub(crate) Vec<Outdated>);

impl Outdated {
    #[must_use = "this only builds the line"]
    pub fn note(&self) -> String {
        let change = match self.settings {
            1 => "1 setting to change for the newest inputs".to_owned(),
            count => format!("{count} settings to change for the newest inputs"),
        };

        match &self.target {
            Some(target) => format!("{target}: {change}"),
            None => change,
        }
    }
}

pub fn check_upgrade(nix: &Nix, config: &Config, ask: Ask) -> Checked<Upgrade> {
    let local = drakeflake_flake::local_hostname(nix.context());
    let mut all: Checked<Upgrade> = Checked::default();
    let mut news = Vec::new();

    for (name, target) in config.targets.for_tray() {
        let host = target
            .nix
            .host
            .as_ref()
            .map_or(local.as_deref(), |host| Some(host.as_str()));

        let (Some(dir), Some(host)) = (
            drakeflake_flake::local_flake_dir(&target.nix.flake_path),
            host,
        ) else {
            continue;
        };

        let file = match UpgradeRecordFile::of(&dir, host) {
            Ok(file) => file,
            Err(error) => {
                drakeflake_log::warn!("the upgrade check is not kept: {error}");
                return all;
            }
        };

        let known = file.read();
        let due = ask == Ask::WhenDue && known.as_ref().is_none_or(|it| is_old(it, unix_now()));

        let record = if due {
            all.tried = true;
            let checked = fresh(nix, target, &file);
            news.extend(
                checked
                    .iter()
                    .flat_map(|record| unknown_in(record, known.as_ref())),
            );
            checked.or(known)
        } else {
            known
        };

        if let Some(record) = record.filter(|record| !record.notices.is_empty()) {
            all.state.0.push(Outdated {
                target: name.map(ToString::to_string),
                settings: record.notices.len(),
            });
        }
    }

    all.news = notification(&news);
    all
}

fn fresh(nix: &Nix, saved: &SavedTarget, file: &UpgradeRecordFile) -> Option<UpgradeRecord> {
    lower_priority();
    drakeflake_log::info!("checking {} with the newest inputs", saved.name);

    let notices = resolve_target(nix, &saved.nix)
        .map_err(PreviewError::Flake)
        .and_then(|target| newest_notices(nix, &target))
        .inspect_err(|error| drakeflake_log::warn!("{} not checked: {error}", saved.name))
        .ok()?;

    let record = UpgradeRecord::new(&notices, unix_now());

    if let Err(error) = file.save(&record) {
        drakeflake_log::warn!("the upgrade check is not kept: {error}");
    }

    Some(record)
}

fn unknown_in(record: &UpgradeRecord, known: Option<&UpgradeRecord>) -> Vec<String> {
    record
        .notices
        .iter()
        .filter(|notice| known.is_none_or(|known| !known.notices.contains(notice)))
        .cloned()
        .collect()
}

const fn is_old(record: &UpgradeRecord, now: i64) -> bool {
    record.checked_at <= now.saturating_sub_unsigned(DAY.as_secs())
}

fn notification(news: &[String]) -> Option<(String, String)> {
    let text = match news {
        [] => return None,
        [only] => format!("{only} changes with the newest inputs."),
        [first, rest @ ..] => {
            format!(
                "{first} and {} more change with the newest inputs.",
                rest.len()
            )
        }
    };

    Some((
        "Your next update needs changes".to_owned(),
        format!("{text} Open DrakeFlake → Upgrade Assistant to see them."),
    ))
}

#[cfg(test)]
mod tests;
