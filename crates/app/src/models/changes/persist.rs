use std::path::PathBuf;

use drakeflake_file::{StagedChanges, StagedSource, StoredStaged};
use drakeflake_plan::ManagedState;

use super::{ChangeModel, ManagedRead};
use crate::hub::{ChangesMsg, Staged};

impl ChangeModel {
    fn staged_file(&self) -> Option<PathBuf> {
        let target = self.hub.target()?;
        drakeflake_file::staged_file(&target.flake, target.host.as_str())
    }

    pub(super) fn persist(&mut self) {
        if self.managed_read == ManagedRead::Pending || !self.restored || self.changes == self.saved
        {
            return;
        }

        let Some(file) = self.staged_file() else {
            return;
        };

        match self.changes.save(&file) {
            Ok(()) => {
                log::debug!(
                    "saved {} staged options, {} packages to {}",
                    self.changes.options().len(),
                    self.changes.packages().len(),
                    file.display()
                );
                self.saved = self.changes.clone();
            }
            Err(error) => log::warn!(
                "cannot save the staged edits to {}: {error}",
                file.display()
            ),
        }
    }

    fn restore_staged(&mut self) {
        let Some(target) = self.hub.target() else {
            return;
        };

        let Some(file) = drakeflake_file::staged_file(&target.flake, target.host.as_str()) else {
            return;
        };

        self.restored = true;
        self.saved = StagedChanges::default();

        let Some(StoredStaged { changes, source }) =
            drakeflake_file::read_staged(&target.flake, target.host.as_str(), &file)
        else {
            return;
        };

        let from = match &source {
            StagedSource::Current => {
                self.saved = changes.clone();
                file.as_path()
            }
            StagedSource::Legacy(legacy) => legacy.as_path(),
        };

        log::info!(
            "restored {} staged options, {} packages from {}",
            changes.options().len(),
            changes.packages().len(),
            from.display()
        );

        self.merge_staged(changes);

        if let StagedSource::Legacy(legacy) = &source {
            drakeflake_file::remove_migrated(legacy);
        }
    }

    pub(super) fn merge_staged(&mut self, restored: StagedChanges) {
        for (name, needed) in self.changes.merge(restored, &self.managed) {
            self.request_check(&name, needed.key, needed.nix_value);
        }
    }

    pub(super) fn handle(&mut self, message: ChangesMsg) {
        match message {
            ChangesMsg::Reset(staged) => {
                self.managed = ManagedState::default();
                self.managed_read = ManagedRead::Pending;

                if staged == Staged::Drop {
                    self.cleared = None;
                    log::debug!(
                        "system changed: dropping {} staged options, {} packages",
                        self.changes.options().len(),
                        self.changes.packages().len()
                    );
                    self.changes.clear();
                    self.checks.clear();
                }
            }
            ChangesMsg::Managed(Ok(state)) => {
                log::debug!(
                    "managed file read: {} options, {} packages",
                    state.options.len(),
                    state.packages.len()
                );
                self.set_managed(state);
                self.restore_staged();
            }
            ChangesMsg::Managed(Err(error)) => {
                log::warn!("cannot read the managed file: {error}");
                self.managed = ManagedState::default();
                self.managed_read = ManagedRead::Failed(error.to_string());
            }
            ChangesMsg::Saved(plan) => {
                log::info!(
                    "saved: {} options, {} packages now managed",
                    plan.options.len(),
                    plan.packages.len()
                );
                self.set_managed(plan);
            }
            ChangesMsg::Pinned(change) => self.stage_from_source(change),
            ChangesMsg::Checked {
                name,
                input,
                result,
            } => self.on_checked(name, input, result.map_err(|error| error.to_string())),
        }
    }

    fn set_managed(&mut self, state: ManagedState) {
        self.managed = state;
        self.managed_read = ManagedRead::Done;
    }
}
