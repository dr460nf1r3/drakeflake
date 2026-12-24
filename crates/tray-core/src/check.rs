use drakeflake_config::TargetName;
use drakeflake_exec::redact_urls;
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
    fn new(target: Option<&TargetName>, input: &LockedInput, compare_url: Option<String>) -> Self {
        Self {
            name: format!("{}{}", prefix(target), input.name),
            locked_at: input.last_modified,
            link: compare_url.or_else(|| input.web_url.clone()),
        }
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

/// `known` holds the updates of the last check, which stay for what cannot be asked now.
pub fn check(nix: &Nix, known: &[InputUpdate]) -> CheckResult {
    let config = drakeflake_config::load().config;
    let results = config
        .targets
        .for_tray()
        .map(|(name, target)| (name, check_flake(nix, name, &target.nix.flake_path, known)))
        .collect();

    joined(results, known)
}

/// A flake that cannot be checked does not hide the updates of the others.
fn joined(results: Vec<(Option<&TargetName>, CheckResult)>, known: &[InputUpdate]) -> CheckResult {
    let mut updates = Vec::new();
    let mut checked = false;
    let mut failure = None;

    for (target, result) in results {
        match result {
            Ok(found) => {
                checked = true;
                updates.extend(found);
            }
            Err(error) => {
                drakeflake_log::warn!("a flake was not checked: {error}");
                failure = Some(error);

                let of_target = prefix(target);
                updates.extend(
                    known
                        .iter()
                        .filter(|update| update.name.starts_with(&of_target))
                        .cloned(),
                );
            }
        }
    }

    match failure {
        Some(error) if !checked => Err(error),
        Some(_) | None => Ok(updates),
    }
}

fn check_flake(
    nix: &Nix,
    name: Option<&TargetName>,
    flake: &str,
    known: &[InputUpdate],
) -> CheckResult {
    let dir = drakeflake_flake::local_flake_dir(flake).ok_or_else(|| {
        drakeflake_log::debug!("{flake} is not a local flake");
        CheckError::NotLocal
    })?;

    drakeflake_log::debug!("checking inputs of {}", dir.display());
    let inputs = drakeflake_flake::lock::read_lock(&dir)?;
    let checked = drakeflake_flake::lock::check_updates(nix.context(), &inputs);

    updates_of(name, checked, known)
}

fn updates_of(
    target: Option<&TargetName>,
    checked: Vec<(&LockedInput, UpdateCheck)>,
    known: &[InputUpdate],
) -> CheckResult {
    let mut updates = Vec::new();
    let mut answered = false;
    let mut failure = None;

    for (input, check) in checked {
        match check {
            UpdateCheck::Available {
                compare_url,
                rev: _,
                lock_url: _,
            } => {
                answered = true;
                updates.push(InputUpdate::new(target, input, compare_url));
            }
            UpdateCheck::UpToDate => answered = true,
            UpdateCheck::Failed { error } => {
                failure.get_or_insert(error);

                // An input that was locked anew since then may have its update already.
                let unchanged = InputUpdate::new(target, input, None);
                updates.extend(
                    known
                        .iter()
                        .find(|update| {
                            update.name == unchanged.name && update.locked_at == unchanged.locked_at
                        })
                        .cloned(),
                );
            }
            UpdateCheck::NotCheckable { reason: _ } | UpdateCheck::Cancelled => {}
        }
    }

    match failure {
        Some(error) if !answered => Err(CheckError::Unreachable(redact_urls(&error))),
        Some(_) | None => Ok(updates),
    }
}

/// Tells the flakes apart when several are saved.
fn prefix(target: Option<&TargetName>) -> String {
    target.map_or_else(String::new, |target| format!("{target}: "))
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
