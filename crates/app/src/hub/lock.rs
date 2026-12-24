use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::lock::{Inputs, LockedInput, UpdateCheck, UpdatePlan};

use super::argv::{arg, echo};
use super::operations::{Exclusive, Logged, Outcome, Reporting};
use super::rebuild::console_elevation;
use super::{Hub, HubError, InputsMsg, LockReadError, SystemMsg, helper_path};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Upstream {
    Check,
    Skip,
}

impl Exclusive {
    pub(super) fn update_lock(&self, dir: &Path, inputs: Inputs<'_>) -> Outcome {
        self.console().log(format!(
            "Updating {} in {}",
            describe_inputs(inputs),
            dir.join("flake.lock").display()
        ));

        let plan = match self.plan_update(dir, inputs) {
            Ok(plan) => plan,
            Err(outcome) => return outcome,
        };

        if plan.is_empty() {
            self.console().log("Everything is up to date.");
            return Outcome::Succeeded;
        }

        // The update always runs as the user: as root, `nix` would fetch any
        // input the flake names (`path:/etc/shadow`) into the readable store.
        let output = match self.lock_output(dir) {
            Ok(output) => output,
            Err(logged) => return logged.into(),
        };

        let mut args: Vec<OsString> = drakeflake_flake::NIX_FEATURES
            .iter()
            .map(arg)
            .chain(plan.args().map(arg))
            .collect();

        if let Some(output) = &output {
            log::debug!(
                "flake.lock is not writable: updating into {} first",
                output.display()
            );
            if let Some(parent) = output.parent()
                && let Err(error) = std::fs::create_dir_all(parent)
            {
                self.console()
                    .error(format!("Cannot create {}: {error}", parent.display()));
                return Outcome::Failed;
            }

            args.extend([arg("--output-lock-file"), arg(output)]);
        }

        self.console().log(echo(OsStr::new("nix"), &args));
        let updated = self.stream_pty(OsStr::new("nix"), &args, dir);

        let done = output.map_or(updated, |output| {
            let installed = updated.then(|| self.install_lock(dir, &output));
            if let Err(error) = std::fs::remove_file(&output)
                && error.kind() != std::io::ErrorKind::NotFound
            {
                log::warn!("cannot remove {}: {error}", output.display());
            }

            installed
        });

        done.then(|| self.verify_update(dir, &plan))
    }

    fn lock_output(&self, dir: &Path) -> Result<Option<PathBuf>, Logged> {
        if lock_writable(dir) {
            return Ok(None);
        }

        match drakeflake_fs::state_dir() {
            Ok(state) => Ok(Some(
                state.join(format!("flake.lock.{}", std::process::id())),
            )),
            Err(error) => {
                self.console()
                    .error(format!("Not updating the lock: {error}"));
                Err(Logged)
            }
        }
    }

    fn plan_update(&self, dir: &Path, inputs: Inputs<'_>) -> Result<UpdatePlan, Outcome> {
        let mut locked = drakeflake_flake::lock::read_lock(dir).map_err(|error| {
            self.console()
                .error(format!("Cannot read flake.lock: {error}"));
            Outcome::Failed
        })?;

        if let Inputs::Named(names) = inputs {
            locked.retain(|input| names.contains(&input.name));
        }

        let checked = {
            let _activity = self
                .console()
                .activity("lock", "Checking flake inputs for updates…");

            drakeflake_flake::lock::check_updates(self.nix().context(), &locked)
        };

        if checked
            .iter()
            .any(|(_, check)| *check == UpdateCheck::Cancelled)
        {
            return Err(Outcome::Cancelled);
        }

        let plan = UpdatePlan::new(&checked, inputs);
        log::debug!("lock update plan: {plan:?}");
        Ok(plan)
    }

    fn verify_update(&self, dir: &Path, plan: &UpdatePlan) -> Outcome {
        let after = match drakeflake_flake::lock::read_lock(dir) {
            Ok(after) => after,
            Err(error) => {
                self.console()
                    .error(format!("Cannot read the updated flake.lock: {error}"));
                return Outcome::Failed;
            }
        };

        let stale = plan.not_updated(&after);

        if stale.is_empty() {
            Outcome::Succeeded
        } else {
            self.console().error(format!(
                "Not updated: {}. Nix kept its cached version. For GitHub inputs this usually means that GitHub's API rate limit was reached. An access token in nix.conf raises it.",
                stale.join(", ")
            ));
            Outcome::Failed
        }
    }

    /// Nix can move some inputs and keep others, so a failed update changes the file too.
    fn announce_update(&self, dir: &Path, before: Option<&[u8]>, outcome: Outcome) {
        if lock_bytes(dir).as_deref() == before {
            return;
        }

        self.mail().inputs.post(InputsMsg::Updated);

        if outcome.is_success() {
            self.console()
                .log("flake.lock updated. Rebuild to start using the new versions.");
            self.mail().system.post(SystemMsg::LockUpdated);
        }
    }

    pub(super) fn replace_lock(&self, dir: &Path, text: &str) -> std::io::Result<Outcome> {
        if lock_replaceable(dir) {
            drakeflake_fs::atomic_write(&dir.join("flake.lock"), text)?;
            return Ok(Outcome::Succeeded);
        }

        let folder = tempfile::tempdir()?;
        let copy = folder.path().join("flake.lock");
        std::fs::write(&copy, text)?;
        Ok(self.install_lock(dir, &copy))
    }

    fn install_lock(&self, dir: &Path, new_lock: &Path) -> Outcome {
        let (Some(helper), Some(elevation)) = (helper_path(), console_elevation(self.console()))
        else {
            self.console().error(
                "flake.lock is not writable and the privileged helper is not available. Update it with `sudo nix flake update` in the flake directory.",
            );
            return Outcome::Failed;
        };

        log::debug!("installing the new flake.lock through {}", helper.display());

        let mut command = elevation.prefix();
        command.extend([arg(&helper), arg("install-lock"), arg(dir), arg(new_lock)]);

        self.in_work_dir(|workdir| self.stream_command(&command, workdir))
    }
}

pub fn load(hub: &Arc<Hub>, flake: String, upstream: Upstream) {
    hub.spawn_persistent("lock", move |hub, nix| {
        let result = read_flake_lock(&flake);
        match &result {
            Ok(inputs) => log::debug!("flake.lock of {flake}: {} inputs", inputs.len()),
            Err(error) => log::warn!("cannot read flake.lock of {flake}: {error}"),
        }

        let to_check = result
            .as_ref()
            .ok()
            .filter(|_| upstream == Upstream::Check)
            .cloned();

        hub.mail.inputs.post(InputsMsg::Lock {
            flake: flake.clone(),
            result,
        });

        if let Some(inputs) = to_check {
            let checked = {
                let _activity = hub
                    .console()
                    .activity("lock", "Checking flake inputs for updates…");

                drakeflake_flake::lock::check_updates(nix.context(), &inputs)
            };

            let checks: Vec<(LockedInput, UpdateCheck)> = checked
                .into_iter()
                .map(|(input, outcome)| (input.clone(), outcome))
                .collect();

            hub.mail.inputs.post(InputsMsg::Checks { flake, checks });
        }
    });
}

pub fn update(hub: &Arc<Hub>, names: Vec<String>) -> Result<(), HubError> {
    if let Some(bad) = names
        .iter()
        .find(|name| !drakeflake_flake::lock::is_input_name(name))
    {
        return Err(HubError::invalid(format!("\"{bad}\" is not an input name")));
    }

    let dir = hub
        .target()
        .and_then(|target| target.local_dir())
        .ok_or_else(|| {
            HubError::invalid("Flake inputs can only be updated for a local flake directory.")
        })?;

    hub.spawn_exclusive("update-lock", Reporting::Shown, move |run| {
        let inputs = requested(&names);
        let before = lock_bytes(&dir);
        let outcome = run.update_lock(&dir, inputs);
        if outcome.is_success() {
            log::info!("lock updated: {}", describe_inputs(inputs));
        }

        run.announce_update(&dir, before.as_deref(), outcome);
        outcome
    })
}

/// The page asks for every input with an empty list.
const fn requested(names: &[String]) -> Inputs<'_> {
    if names.is_empty() {
        Inputs::All
    } else {
        Inputs::Named(names)
    }
}

fn describe_inputs(inputs: Inputs<'_>) -> String {
    match inputs {
        Inputs::All => "all inputs".to_owned(),
        Inputs::Named(names) => names.join(", "),
    }
}

fn read_flake_lock(flake: &str) -> Result<Vec<LockedInput>, LockReadError> {
    let dir = drakeflake_flake::local_flake_dir(flake).ok_or(LockReadError::NotLocal)?;

    drakeflake_flake::lock::read_lock(&dir).map_err(LockReadError::Read)
}

fn lock_bytes(dir: &Path) -> Option<Vec<u8>> {
    std::fs::read(dir.join("flake.lock")).ok()
}

/// A replaced file is written next to the old one first, which the folder has to allow.
fn lock_replaceable(dir: &Path) -> bool {
    lock_writable(dir) && can_create_in(dir)
}

fn lock_writable(dir: &Path) -> bool {
    match std::fs::OpenOptions::new()
        .append(true)
        .open(dir.join("flake.lock"))
    {
        Ok(_) => true,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => can_create_in(dir),
        Err(_) => false,
    }
}

fn can_create_in(dir: &Path) -> bool {
    let probe = dir.join(".drakeflake-write-test");
    let created = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .is_ok();

    if created && let Err(err) = std::fs::remove_file(&probe) {
        log::warn!("cannot remove the write probe {}: {err}", probe.display());
    }

    created
}

#[cfg(test)]
mod tests;
