use std::ffi::{OsStr, OsString};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use drakeflake_flake::Target;
use drakeflake_render::OptionName;
use drakeflake_state::ManagedState;

use super::super::apply::Saved;
use super::super::argv::{arg, echo};
use super::super::commit::{PendingFile, commit_applied};
use super::super::operations::{Exclusive, Outcome};
use super::super::reload::{self, BeforeWrite};
use super::super::{HubError, InputsMsg, Mode, unapplied};
use super::verdict::verify;
use super::{
    Affects, ChangeSet, FileChange, Handover, InGit, LOCK_FILE, Progress, Verdict, inside, put,
    untrack,
};

/// What a later step that fails has to put back.
#[derive(Default)]
pub struct PutBack<'a> {
    dir: PathBuf,
    files: Vec<&'a FileChange>,
    lock: LockBefore,
}

/// `flake.lock` before Nix wrote it.
#[derive(Default)]
enum LockBefore {
    #[default]
    NotWritten,
    Missing,
    Text(String),
}

impl Exclusive {
    pub(in crate::hub) fn write_changes(
        &self,
        set: &ChangeSet,
        tell: impl Fn(Progress),
    ) -> Outcome {
        if let Some(project) = &set.project {
            let outcome = self
                .write_files(&project.dir, set)
                .map_or_else(|failed| failed, |_| Outcome::Succeeded);

            tell(Progress::Written(outcome));
            return outcome;
        }

        let written = self
            .session()
            .target()
            .and_then(|target| Some((target.local_dir()?, target)))
            .ok_or_else(|| {
                self.console().error(HubError::NoLocalFlake.to_string());
                Outcome::Failed
            })
            .and_then(|(dir, target)| Ok((self.write_all(&target, &dir, set)?, target)));

        let (saved, target) = match written {
            Ok(written) => written,
            Err(outcome) => {
                tell(Progress::Written(outcome));
                return outcome;
            }
        };

        tell(Progress::Written(Outcome::Succeeded));

        if set.changes_inputs() {
            self.mail().inputs.post(InputsMsg::Updated);
        }

        let verdict = self.verified(&target, set);

        if let Some(verdict) = &verdict {
            tell(Progress::Verified(verdict.clone()));
        }

        if let (Some((handover, InGit::Together)), Some(saved)) = (&set.generated, saved) {
            self.commit_together(&set.own, handover, saved, verdict.as_ref());
        }

        Outcome::Succeeded
    }

    fn write_all(
        &self,
        target: &Target,
        dir: &Path,
        set: &ChangeSet,
    ) -> Result<Option<Saved>, Outcome> {
        if let Some((handover, _)) = &set.generated {
            handover
                .check_unedited(self.session(), self.nix(), dir)
                .map_err(|error| {
                    self.console()
                        .error(format!("Nothing was changed: {error}"));
                    Outcome::Failed
                })?;

            return self
                .save_state(target, &handover.after, Mode::Save, set)
                .map(Some);
        }

        let previous = self
            .session()
            .managed_file()
            .ok()
            .filter(|_| !set.changes_inputs())
            .and_then(|entry| {
                reload::state_before_write(self.hub().services(), self.nix(), &entry)
            });

        self.write_own(target, set)?;

        if set.sets_own_options()
            && let Ok(path) = self.session().managed_file()
            && let Ok(settings) = self.session().load_managed(&path)
        {
            unapplied::saved(self, target, settings.clone(), &settings, true);
        }

        let state = previous
            .as_ref()
            .map(|before| before.state.clone())
            .unwrap_or_default();

        self.reload_after(set, previous, state);
        Ok(None)
    }

    /// Writes the files of the user, all of them or none, with a lock that fits.
    pub(in crate::hub) fn write_own<'a>(
        &self,
        target: &Target,
        set: &'a ChangeSet,
    ) -> Result<PutBack<'a>, Outcome> {
        if set.own.is_empty() {
            return Ok(PutBack::default());
        }

        let dir = target.local_dir().ok_or(Outcome::Failed)?;
        self.write_files(&dir, set)
    }

    fn write_files<'a>(&self, dir: &Path, set: &'a ChangeSet) -> Result<PutBack<'a>, Outcome> {
        let lock = if set.changes_inputs() {
            read_lock(dir).map_err(|error| {
                self.console()
                    .error(format!("{LOCK_FILE} cannot be read: {error}"));
                Outcome::Failed
            })?
        } else {
            LockBefore::NotWritten
        };

        let mut done = PutBack {
            dir: dir.to_path_buf(),
            files: Vec::new(),
            lock,
        };

        for change in &set.own {
            let texts = (change.before.as_str(), change.after.as_str());

            if let Err(error) = put(self.nix().context(), dir, &change.file, texts) {
                self.console()
                    .error(format!("{} was not changed: {error}", change.file));
                self.put_back(&done);
                return Err(Outcome::Failed);
            }

            done.files.push(change);
            self.console().log(format!("Changed {}", change.file));
        }

        if set.removes_flake() {
            self.put_old_lock(dir, &LockBefore::Missing);
        }

        if set.changes_inputs() {
            let pinned = set
                .project
                .as_ref()
                .map_or(&[][..], |project| &project.locked);

            let locked = self.lock_inputs(dir, pinned);

            if !locked.is_success() {
                self.put_back(&done);
                return Err(locked);
            }
        }

        Ok(done)
    }

    fn lock_inputs(&self, dir: &Path, pinned: &[(String, String)]) -> Outcome {
        let overrides = pinned
            .iter()
            .flat_map(|(name, address)| ["--override-input", name, address]);

        let args: Vec<OsString> = drakeflake_flake::NIX_FEATURES
            .iter()
            .map(arg)
            .chain(["flake", "lock"].map(arg))
            .chain(overrides.map(arg))
            .collect();

        self.console().log(echo(OsStr::new("nix"), &args));
        self.stream_pty(OsStr::new("nix"), &args, dir)
    }

    pub(in crate::hub) fn put_back(&self, done: &PutBack<'_>) {
        for change in &done.files {
            let texts = (change.after.as_str(), change.before.as_str());

            match put(self.nix().context(), &done.dir, &change.file, texts) {
                Ok(()) => self.console().log(format!("Put back {}", change.file)),
                Err(error) => self
                    .console()
                    .error(format!("{} was not put back: {error}", change.file)),
            }
        }

        self.put_old_lock(&done.dir, &done.lock);
    }

    fn put_old_lock(&self, dir: &Path, before: &LockBefore) {
        let lock = dir.join(LOCK_FILE);

        let done = match before {
            LockBefore::NotWritten => return,
            LockBefore::Missing => match std::fs::remove_file(&lock) {
                Err(error) if error.kind() == ErrorKind::NotFound => return,
                removed => removed.map(|()| {
                    untrack(self.nix().context(), &lock);
                    Outcome::Succeeded
                }),
            },
            LockBefore::Text(text) => {
                if std::fs::read_to_string(&lock).is_ok_and(|now| now == *text) {
                    return;
                }

                self.replace_lock(dir, text)
            }
        };

        match done {
            Ok(Outcome::Succeeded) => self.console().log(format!("Put back {LOCK_FILE}")),
            Ok(Outcome::Failed | Outcome::Cancelled) => self
                .console()
                .error(format!("{LOCK_FILE} was not put back.")),
            Err(error) => self
                .console()
                .error(format!("{LOCK_FILE} was not put back: {error}")),
        }
    }

    /// Other inputs need a whole load, which [`InputsMsg::Updated`] brings.
    pub(in crate::hub) fn reload_after(
        &self,
        set: &ChangeSet,
        previous: Option<BeforeWrite>,
        state: ManagedState,
    ) {
        if set.changes_inputs() {
            self.session().note_written_layout();
            return;
        }

        let (previous, options) = to_read_again(set, previous);
        reload::reload_after_write(self.hub(), self.nix(), previous, state, options);
    }

    /// `None` when there is nothing to check.
    fn verified(&self, target: &Target, set: &ChangeSet) -> Option<Verdict> {
        if set.checks.is_empty() {
            return None;
        }

        let _activity = self
            .console()
            .activity("own-files", "Checking the new value…");

        let verdict = verify(self.nix(), target, &set.checks);
        let console = self.console();

        match &verdict {
            Verdict::AsWanted => console.log("The check after the write found no problem."),
            Verdict::Different { option, value } => {
                console.warn(format!("{option} has another value now: {value}"));
            }
            Verdict::Broken { option, error } if error.is_empty() => {
                console.error(format!("{option} cannot be evaluated any more."));
            }
            Verdict::Broken { option, error } => {
                console.error(format!("{option} cannot be evaluated any more: {error}"));
            }
            Verdict::Remains { option, files } => console.warn(format!(
                "{option} is still set by {}",
                if files.is_empty() { "a module" } else { files }
            )),
            Verdict::Unknown(reason) => {
                console.warn(format!("The new value was not checked: {reason}"));
            }
        }

        Some(verdict)
    }

    /// A move that went wrong is likely to be undone, so it waits for the next commit.
    fn commit_together(
        &self,
        own: &[FileChange],
        handover: &Handover,
        saved: Saved,
        verdict: Option<&Verdict>,
    ) {
        let Saved {
            prepared,
            mut written,
            before: _,
        } = saved;

        let Some(dir) = prepared.dir.as_deref() else {
            return;
        };

        let mut paths = Vec::new();

        for change in own {
            if let Ok(file) = inside(dir, Path::new(&change.file)) {
                self.hub().pending_files().add(PendingFile {
                    path: file.path.clone(),
                    before: change.before.clone(),
                    after: change.after.clone(),
                });

                paths.push((file.path, change.after.clone()));
            }
        }

        let is_ready = verdict == Some(&Verdict::AsWanted)
            && (prepared.created_repository
                || paths
                    .iter()
                    .all(|(path, _)| self.hub().pending_files().holds_only_ours(self, dir, path)));

        if is_ready {
            written.write.extend(paths);

            commit_applied(
                self,
                &prepared,
                &written,
                Some(&handover.before),
                &handover.after,
            );
        }
    }
}

fn read_lock(dir: &Path) -> std::io::Result<LockBefore> {
    match std::fs::read_to_string(dir.join(LOCK_FILE)) {
        Ok(text) => Ok(LockBefore::Text(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(LockBefore::Missing),
        Err(error) => Err(error),
    }
}

/// Without the state before the write, every value is read again.
fn to_read_again(
    set: &ChangeSet,
    previous: Option<BeforeWrite>,
) -> (Option<BeforeWrite>, Vec<OptionName>) {
    match &set.affects {
        Affects::Options(options) => (previous, options.clone()),
        Affects::Anything => (None, Vec::new()),
    }
}

#[cfg(test)]
mod tests;
