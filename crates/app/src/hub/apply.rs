mod render_error;
mod save;
#[cfg(test)]
mod tests;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_file::ManagedStateExt as _;
use drakeflake_flake::{SystemKind, Target};
use drakeflake_plan::WritePlan;
use drakeflake_state::ManagedState;
pub use render_error::RenderError;

use super::changeset::{Affects, ChangeSet};
use super::commit::Prepared;
use super::operations::{Exclusive, Operation, Outcome};
use super::rescue::record;
use super::session::Session;
use super::setup::ImportCheck;
use super::system::module_kind;
use super::{ChangesMsg, Hub, HubError, Mode, import, reload, target, unapplied};
use crate::hub::load;

pub(super) struct Saved {
    pub prepared: Prepared,
    pub written: WritePlan,
    /// Unknown when the values were not current before the write.
    pub before: Option<ManagedState>,
}

impl Exclusive {
    pub(super) fn save_and_rebuild(
        &self,
        plan: &ManagedState,
        mode: Mode,
        rebuild: impl FnOnce(&Self, &Target) -> Outcome,
    ) -> Outcome {
        let Some(target) = self.session().target() else {
            self.console().error(HubError::NoTarget.to_string());
            return Outcome::Failed;
        };

        if let Err(stopped) = self.confirm_host(&target, mode) {
            return stopped;
        }

        let alone = ChangeSet::new(Vec::new(), Affects::Options(Vec::new()));

        let saved = match self.save_state(&target, plan, mode, &alone) {
            Ok(saved) => saved,
            Err(outcome) => return outcome,
        };

        let outcome = rebuild(self, &target);

        if outcome.is_success() {
            super::commit::commit_applied(
                self,
                &saved.prepared,
                &saved.written,
                saved.before.as_ref(),
                plan,
            );
            record::activated(self, &target, mode);
        }

        unapplied::ended(self, &target, mode, outcome);
        outcome
    }

    /// Writes the generated files and the files of the user in `set`, all of them or none.
    pub(super) fn save_state(
        &self,
        target: &Target,
        state: &ManagedState,
        mode: Mode,
        set: &ChangeSet,
    ) -> Result<Saved, Outcome> {
        let (path, rendered) = self
            .prepare_plan(target, state, mode)
            .ok_or(Outcome::Failed)?;

        let previous = reload::state_before_write(self.hub().services(), self.nix(), &path);
        let earlier = self.session().load_managed(&path);
        let own = self.write_own(target, set)?;

        let written = self
            .save_plan(&path, rendered)
            .inspect_err(|_| self.put_back(&own))?;

        let prepared = if set.is_committed() {
            super::commit::prepare(self, target)
        } else {
            Prepared::default()
        };

        if let Ok(earlier) = earlier {
            let unbuilt = self.hub().operations().unbuilt();
            unbuilt.note_saved(target, earlier.clone());

            unapplied::saved(self, target, earlier, state, set.sets_own_options());
        }

        self.track_written(&written);
        self.mail().changes.post(ChangesMsg::Saved(state.clone()));

        let before = previous.as_ref().map(|before| before.state.clone());

        if prepared.created_repository {
            self.session().note_written_layout();
            load::restart(self.hub());
        } else {
            self.reload_after(set, previous, state.clone());
        }

        Ok(Saved {
            prepared,
            written,
            before,
        })
    }

    pub(super) fn prepare_plan(
        &self,
        target: &Target,
        plan: &ManagedState,
        mode: Mode,
    ) -> Option<(PathBuf, drakeflake_file::Rendered)> {
        let (path, rendered) = match render_plan(self.session(), plan) {
            Ok(result) => result,
            Err(errors) => {
                for error in errors.messages() {
                    self.console().error(format!("Invalid value: {error}"));
                }

                return None;
            }
        };

        let texts = core::iter::once((path.as_path(), &rendered.entry)).chain(
            rendered
                .parts
                .iter()
                .map(|part| (part.path.as_path(), &part.text)),
        );

        for (file, text) in texts {
            if let Err(error) = drakeflake_file::check_syntax(self.nix().context(), text) {
                self.console().error(format!(
                    "Generated file {} failed the syntax check:\n{error}",
                    file.display()
                ));
                return None;
            }
        }

        if mode != Mode::Save && !self.is_imported(target, &path) {
            return None;
        }

        Some((path, rendered))
    }

    fn is_imported(&self, target: &Target, path: &Path) -> bool {
        let inside = target
            .local_dir()
            .filter(|dir| drakeflake_file::is_inside(dir, path));

        let found = match inside {
            Some(dir) if drakeflake_file::is_imported(&dir, path) => ImportCheck::Imported,
            Some(_) => import::ask_nix(self.console(), self.nix(), target, path),
            None => ImportCheck::Missing,
        };

        match found {
            ImportCheck::Imported => {
                let session = self.session();
                session.set_evaluated_import(session.generation(), Some(path.to_path_buf()));
                return true;
            }
            ImportCheck::Missing => self.console().error(format!(
                "Not rebuilding: the flake does not import {}. Add it to the imports of host \"{}\" first (Save only still works).",
                path.display(),
                target.host
            )),
            ImportCheck::Failed(error) => self.console().error(format!(
                "Not rebuilding: no file of the flake names {} in its imports, and Nix cannot tell whether host \"{}\" uses it (Save only still works):\n{error}",
                path.display(),
                target.host
            )),
        }

        false
    }

    fn run_restore(&self, backup: &Path) -> Outcome {
        let state = match fs::read_to_string(backup)
            .map_err(|err| format!("Cannot read {}: {err}", backup.display()))
            .and_then(|text| {
                ManagedState::parse(&text)
                    .map_err(|error| error.to_string())?
                    .ok_or_else(|| format!("{} holds no settings", backup.display()))
            }) {
            Ok(state) => state,
            Err(error) => {
                self.console().error(error);
                return Outcome::Failed;
            }
        };

        let outcome = self.save_and_rebuild(&state, Mode::Save, |_, _| Outcome::Succeeded);

        if outcome.is_success() {
            self.console()
                .log(format!("Restored the settings from {}", backup.display()));
        }

        outcome
    }
}

pub fn start(hub: &Arc<Hub>, plan: ManagedState, mode: Mode) -> Result<(), HubError> {
    log::info!("apply started ({})", mode.verb());
    let operation = if mode == Mode::Save {
        Operation::Save
    } else {
        Operation::Apply
    };

    hub.spawn_exclusive(operation, move |run| {
        run.save_and_rebuild(&plan, mode, |run, target| {
            if mode == Mode::Save {
                Outcome::Succeeded
            } else {
                run.rebuild(target, mode)
            }
        })
    })
}

pub fn take_back(hub: &Arc<Hub>, backup: PathBuf) -> Result<(), HubError> {
    log::info!("taking back a save with {}", backup.display());

    hub.spawn_exclusive(Operation::Restore, move |run| {
        let saved = run
            .session()
            .managed_file()
            .ok()
            .and_then(|path| run.session().load_managed(&path).ok());

        let outcome = run.run_restore(&backup);

        if outcome.is_success()
            && let Some(saved) = saved
        {
            run.mail().changes.post(ChangesMsg::TakenBack(saved));
        }

        outcome
    })
}

pub fn restore(hub: &Arc<Hub>, backup: PathBuf) -> Result<(), HubError> {
    log::info!("restoring {}", backup.display());
    hub.spawn_exclusive(Operation::Restore, move |run| run.run_restore(&backup))
}

pub fn track_in_git(hub: &Arc<Hub>) {
    let started = hub.spawn_exclusive(Operation::TrackInGit, |run| {
        let (generation, target) = run
            .session()
            .read(|state| (state.generation, state.target.clone()));

        let Some(target) = target else {
            log::warn!("git add requested without a selected system");
            return Outcome::Failed;
        };

        let path = match run.session().managed_file() {
            Ok(path) => path,
            Err(error) => {
                log::warn!("git add skipped, no managed file: {error}");
                return Outcome::Failed;
            }
        };

        let outcome = match drakeflake_file::git_track(run.nix().context(), &path) {
            Ok(()) => {
                run.console()
                    .log(format!("{} is now tracked by git.", path.display()));
                Outcome::Succeeded
            }
            Err(error) => {
                run.console().error(format!("git add failed: {error}"));
                Outcome::Failed
            }
        };

        target::check(run.hub().services(), run.nix(), generation, &target);
        outcome
    });

    if let Err(error) = started {
        hub.log_error(error.to_string());
    }
}

pub(super) fn render_plan(
    session: &Session,
    plan: &ManagedState,
) -> Result<(PathBuf, drakeflake_file::Rendered), RenderError> {
    let path = session.managed_file().map_err(RenderError::File)?;

    let layout = session.layout();
    let folder = drakeflake_file::settings_folder(&path);
    let kind = session
        .target()
        .map_or_else(SystemKind::native, |it| it.kind);

    let rendered = plan
        .render_module(&layout, folder.as_deref(), module_kind(kind))
        .map_err(RenderError::Values)?;

    Ok((path, rendered))
}
