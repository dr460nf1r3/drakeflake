use std::path::Path;

use drakeflake_checkup::FLAKE_FILE;
use drakeflake_flake::Target;
use drakeflake_plan::WritePlan;
use drakeflake_render::OptionName;

use super::super::apply::Saved;
use super::super::checkup::FileChange;
use super::super::commit::{PendingFile, Prepared, commit_applied};
use super::super::operations::{Exclusive, Outcome};
use super::super::{HubError, Mode, reload};
use super::moving::{generated_changes, load};
use super::place::inside;
use super::verdict::{Verdict, verify};
use super::{Handover, OwnFileError, OwnFilesMsg, OwnPlan};

impl Exclusive {
    pub(super) fn write_own(
        &self,
        dir: &Path,
        plan: &OwnPlan,
        tell: impl Fn(OwnFilesMsg) + Copy,
        written: impl Fn(Outcome) -> OwnFilesMsg,
    ) -> Outcome {
        let Some(target) = self.session().target() else {
            self.console().error(HubError::NoTarget.to_string());
            tell(written(Outcome::Failed));
            return Outcome::Failed;
        };

        let check = || {
            tell(written(Outcome::Succeeded));
            self.verified(&target, plan, tell)
        };

        let outcome = plan.handover.as_ref().map_or_else(
            || self.write_only_own(dir, plan, check),
            |handover| self.move_setting(&target, dir, (plan, handover), check),
        );

        if !outcome.is_success() {
            tell(written(outcome));
        }

        outcome
    }

    fn verified(&self, target: &Target, plan: &OwnPlan, tell: impl Fn(OwnFilesMsg)) -> Verdict {
        if plan.checks.is_empty() {
            return Verdict::Unknown(String::new());
        }

        let _activity = self
            .console()
            .activity("own-files", "Checking the new value…");

        let verdict = verify(self.nix(), target, &plan.checks);

        match &verdict {
            Verdict::AsWanted => self
                .console()
                .log("The check after the write found no problem.".to_owned()),
            Verdict::Different { option, value } => self
                .console()
                .warn(format!("{option} has another value now: {value}")),
            Verdict::Broken { option, error } => self
                .console()
                .error(format!("{option} cannot be evaluated any more: {error}")),
            Verdict::Remains { option, files } => self.console().warn(format!(
                "{option} is still set by {}",
                if files.is_empty() { "a module" } else { files }
            )),
            Verdict::Unknown(reason) => self
                .console()
                .warn(format!("The new value was not checked: {reason}")),
        }

        tell(OwnFilesMsg::Verified(verdict.clone()));
        verdict
    }

    fn write_only_own(
        &self,
        dir: &Path,
        plan: &OwnPlan,
        check: impl FnOnce() -> Verdict,
    ) -> Outcome {
        let outcome = self.write_and_reload(dir, &plan.own, plan.touched.clone());

        if outcome.is_success() {
            check();
        }

        outcome
    }

    /// `touched` are the options that the changes set, or no longer set.
    pub(in crate::hub) fn write_and_reload(
        &self,
        dir: &Path,
        changes: &[FileChange],
        touched: Vec<OptionName>,
    ) -> Outcome {
        // Other inputs can change any value.
        let keeps_inputs = !changes.iter().any(|change| change.file == FLAKE_FILE);

        let previous = self
            .session()
            .managed_file()
            .ok()
            .filter(|_| keeps_inputs)
            .and_then(|entry| {
                reload::state_before_write(self.hub().services(), self.nix(), &entry)
            });

        let outcome = self.fix_files(dir, changes);

        if outcome.is_success() {
            let state = previous
                .as_ref()
                .map(|before| before.state.clone())
                .unwrap_or_default();

            reload::reload_after_write(self.hub(), self.nix(), previous, state, touched);
        }

        outcome
    }

    fn move_setting(
        &self,
        target: &Target,
        dir: &Path,
        (plan, handover): (&OwnPlan, &Handover),
        check: impl FnOnce() -> Verdict,
    ) -> Outcome {
        if let Err(error) = self.is_as_reviewed(dir, handover) {
            self.console().error(format!("Nothing was moved: {error}"));
            return Outcome::Failed;
        }

        let Some((path, rendered)) = self.prepare_plan(target, &handover.after, Mode::Save) else {
            return Outcome::Failed;
        };

        let previous = reload::state_before_write(self.hub().services(), self.nix(), &path);
        let outcome = self.fix_files(dir, &plan.own);

        if !outcome.is_success() {
            return outcome;
        }

        let mut written = match self.save_plan(&path, rendered) {
            Ok(written) => written,
            Err(failed) => {
                self.undo(dir, &plan.own.iter().collect::<Vec<_>>());
                return failed;
            }
        };

        add_own(&mut written, dir, plan);

        let prepared = self.show_saved(
            target,
            previous,
            Saved {
                written: &written,
                state: &handover.after,
                own: plan.touched.clone(),
            },
        );

        // A move that went wrong is likely to be undone.
        if check() == Verdict::AsWanted {
            commit_applied(
                self,
                &prepared,
                &written,
                Some(&handover.before),
                &handover.after,
            );
        } else {
            self.leave_for_next_commit(&prepared, plan);
        }

        Outcome::Succeeded
    }

    fn leave_for_next_commit(&self, prepared: &Prepared, plan: &OwnPlan) {
        let Some(dir) = prepared.dir.as_deref() else {
            return;
        };

        for change in &plan.own {
            if let Ok(file) = inside(dir, Path::new(&change.file)) {
                self.hub().pending_files().add(PendingFile {
                    path: file.path,
                    before: change.before.clone(),
                    after: change.after.clone(),
                });
            }
        }
    }

    /// The generated files would be written anew, so an edit since the review would be lost.
    fn is_as_reviewed(&self, dir: &Path, handover: &Handover) -> Result<(), OwnFileError> {
        let entry = self.session().managed_file()?;
        let now = generated_changes(self.session(), self.nix(), dir, &handover.after)?;
        let texts = |change: &FileChange| (change.before.clone(), change.after.clone());

        let same = load(self.session(), &entry)? == handover.before
            && now
                .iter()
                .map(texts)
                .eq(handover.generated.iter().map(texts));

        if same {
            Ok(())
        } else {
            Err(OwnFileError::Changed)
        }
    }
}

fn add_own(written: &mut WritePlan, dir: &Path, plan: &OwnPlan) {
    for change in &plan.own {
        if let Ok(file) = inside(dir, Path::new(&change.file)) {
            written.write.insert(file.path, change.after.clone());
        }
    }
}
