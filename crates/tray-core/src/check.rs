use drakeflake_config::TargetName;
use drakeflake_flake::Nix;
use drakeflake_flake::lock::{LockedInput, UpdateCheck};

use crate::error::CheckError;

const DAY_SECONDS: i64 = 24 * 60 * 60;

pub type CheckResult = Result<Vec<InputUpdate>, CheckError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputUpdate {
    pub name: String,
    pub locked_at: Option<i64>,
    pub link: Option<String>,
}

impl InputUpdate {
    /// `target` tells the flakes apart when several are saved.
    fn new(target: Option<&TargetName>, input: &LockedInput, check: UpdateCheck) -> Option<Self> {
        let UpdateCheck::Available {
            compare_url,
            rev: _,
            lock_url: _,
        } = check
        else {
            return None;
        };

        Some(Self {
            name: target.map_or_else(
                || input.name.clone(),
                |target| format!("{target}: {}", input.name),
            ),
            locked_at: input.last_modified,
            link: compare_url.or_else(|| input.web_url.clone()),
        })
    }

    #[must_use = "this only formats the label"]
    pub fn label(&self, now: i64) -> String {
        let Some(locked_at) = self.locked_at else {
            return self.name.clone();
        };

        let age = match (now - locked_at).max(0) / DAY_SECONDS {
            0 => "today".to_owned(),
            1 => "1 day ago".to_owned(),
            days => format!("{days} days ago"),
        };

        format!("{} — locked {age}", self.name)
    }
}

/// The inputs the last notification named, so the same updates are announced once.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Notified {
    names: Vec<String>,
}

impl Notified {
    pub fn clear(&mut self) {
        self.names.clear();
    }

    pub fn report(&mut self, result: &CheckResult, notify: impl Fn(&str, &str)) {
        match result {
            Ok(updates) if updates.is_empty() => drakeflake_log::info!("inputs up to date"),
            Ok(updates) => drakeflake_log::info!("updates available: {}", names(updates)),
            Err(error) => drakeflake_log::warn!("check failed: {error}"),
        }

        let Ok(updates) = result else {
            return;
        };

        // Once everything is up to date, the next update of the same input is news again.
        if updates.is_empty() {
            self.names.clear();
            return;
        }

        if updates
            .iter()
            .map(|update| &update.name)
            .ne(self.names.iter())
        {
            notify(
                "Flake updates available",
                &format!(
                    "{} can be updated. Open DrakeFlake → Inputs to update.",
                    names(updates)
                ),
            );
            self.names = updates.iter().map(|update| update.name.clone()).collect();
        }
    }
}

pub fn check(nix: &Nix) -> CheckResult {
    let config = drakeflake_config::load().config;
    let results = config
        .targets
        .for_tray()
        .map(|(name, target)| check_flake(nix, name, &target.nix.flake_path))
        .collect();

    joined(results)
}

/// A flake that cannot be checked does not hide the updates of the others.
fn joined(results: Vec<CheckResult>) -> CheckResult {
    let mut updates = Vec::new();
    let mut checked = false;
    let mut failure = None;

    for result in results {
        match result {
            Ok(found) => {
                checked = true;
                updates.extend(found);
            }
            Err(error) => {
                drakeflake_log::warn!("a flake was not checked: {error}");
                failure = Some(error);
            }
        }
    }

    match failure {
        Some(error) if !checked => Err(error),
        Some(_) | None => Ok(updates),
    }
}

fn check_flake(nix: &Nix, name: Option<&TargetName>, flake: &str) -> CheckResult {
    let dir = drakeflake_flake::local_flake_dir(flake).ok_or_else(|| {
        drakeflake_log::debug!("{flake} is not a local flake");
        CheckError::NotLocal
    })?;

    drakeflake_log::debug!("checking inputs of {}", dir.display());
    let inputs = drakeflake_flake::lock::read_lock(&dir)?;
    let checked = drakeflake_flake::lock::check_updates(nix.context(), &inputs);

    Ok(checked
        .into_iter()
        .filter_map(|(input, check)| InputUpdate::new(name, input, check))
        .collect())
}

#[must_use = "this only joins the names"]
pub fn names(updates: &[InputUpdate]) -> String {
    updates
        .iter()
        .map(|update| update.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests;
