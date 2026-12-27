use drakeflake_file::{StagedChanges, StagedSource, StoredStaged};
use drakeflake_state::ManagedState;

use super::{ChangeModel, ManagedRead};
use crate::hub::{ChangesMsg, Staged, customise};

impl ChangeModel {
    pub(super) fn persist(&mut self) {
        let Some(file) = self.draft.as_ref().filter(|_| self.changes != self.saved) else {
            return;
        };

        match self.changes.save(file) {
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

        // The edits in memory are newer than the file they were restored from.
        if self.draft.as_ref() == Some(&file) {
            return;
        }

        self.draft = Some(file.clone());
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
        let checks = self.changes.merge(restored);
        self.normalize();

        for (setting, needed) in checks {
            self.request_check(setting, needed);
        }
    }

    pub(super) fn handle(&mut self, message: ChangesMsg) {
        match message {
            ChangesMsg::Reset(staged) => self.reset(staged),
            ChangesMsg::Managed(Ok(state)) => {
                log::debug!(
                    "managed file read: {} options, {} packages",
                    state.options.len(),
                    state.packages.len()
                );
                self.set_managed(state);
                self.restore_staged();
                self.hub
                    .check_packages(self.changes.added_packages().cloned().collect());
            }
            ChangesMsg::Managed(Err(error)) => {
                log::warn!("cannot read the managed file: {error}");
                self.managed = ManagedState::default();
                self.managed_read = ManagedRead::Failed(error.to_string());
                self.restore_staged();
            }
            ChangesMsg::Saved(plan) => {
                log::info!(
                    "saved: {} options, {} packages now managed",
                    plan.options.len(),
                    plan.packages.len()
                );

                if self.plan() == plan {
                    self.applied = Some((plan.clone(), self.changes.clone()));
                }

                self.set_managed(plan);
                self.impact.outdate();
            }
            ChangesMsg::TakenBack(saved) => {
                if let Some((_, changes)) = self.applied.take().filter(|(plan, _)| *plan == saved) {
                    self.merge_staged(changes);
                }
            }
            ChangesMsg::Pinned(change) => self.stage_from_source(change),
            ChangesMsg::Customised(attr, custom) => self.stage_custom(&attr, custom),
            ChangesMsg::FlakeModules(modules) => self.stage_flake_modules(modules),
            ChangesMsg::InputRemoved(input) => self.changes.drop_input(&input),
            ChangesMsg::Checked {
                setting,
                input,
                result,
                explained,
            } => {
                let result = result.map_err(|error| error.to_string());
                self.on_checked(setting, input, result, explained);
            }
            ChangesMsg::Impact(message) => self.impact.handle(message),
            ChangesMsg::Options(settings) => self.stage_all(settings),
            ChangesMsg::Recipe(bundle) => self.stage_recipe(bundle),
        }
    }

    fn reset(&mut self, staged: Staged) {
        self.managed = ManagedState::default();
        self.managed_read = ManagedRead::Pending;
        self.impact.outdate();

        if staged == Staged::Drop {
            self.impact.forget();
            self.cleared = None;
            self.applied = None;
            self.draft = None;
            log::debug!(
                "system changed: dropping {} staged options, {} packages",
                self.changes.options().len(),
                self.changes.packages().len()
            );
            self.changes.clear();
            self.checks.clear();
        }
    }

    fn set_managed(&mut self, state: ManagedState) {
        customise::look_for_vanished(&self.hub, &state);
        self.managed = state;
        self.managed_read = ManagedRead::Done;
    }
}
