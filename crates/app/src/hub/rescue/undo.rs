//! Takes saves back with one new commit for each. The history of the flake is never rewritten.

mod refusal;

use core::time::Duration;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;

use drakeflake_closure::{OlderStart, system_profile};
use drakeflake_exec::{CancelToken, Context};
use drakeflake_flake::Target;
use drakeflake_git::Repository;
pub use refusal::Refusal;

use super::record::{Save, SaveFile};
use super::{RescueMsg, is_stand_in, root};
use crate::hub::argv::{arg, echo};
use crate::hub::changeset::{self, FileChange};
use crate::hub::commit::identity;
use crate::hub::generations::generation_by_id;
use crate::hub::gitsync::Stop;
use crate::hub::operations::{Exclusive, Operation, Outcome};
use crate::hub::system::System;
use crate::hub::{Hub, HubError, Mode, Ticket};

const ABORT_TIMEOUT: Duration = Duration::from_secs(60);

/// What the undo of `commits`, the newest first, changes.
#[derive(Debug, Default)]
pub struct Review {
    pub commits: Vec<String>,
    pub files: Vec<FileChange>,
}

impl Exclusive {
    /// The older generation becomes the default first, so the next start is safe whatever follows.
    fn keep_and_undo(
        &self,
        target: &Target,
        dir: &Path,
        start: &OlderStart,
        commits: &[String],
    ) -> Result<(), Stop> {
        let files = check(Repository::at(self.nix().context(), dir), commits)
            .map_err(|refusal| because(&refusal))?;

        self.keep(&root(), target, start)?;
        self.undo(target, dir, commits, &files)
    }

    fn undo(
        &self,
        target: &Target,
        dir: &Path,
        commits: &[String],
        files: &[String],
    ) -> Result<(), Stop> {
        let undone = self.revert(dir, commits, files)?;

        if let Some(file) = SaveFile::for_hub(self.hub().caches()) {
            file.add(
                undone
                    .into_iter()
                    .zip(commits)
                    .map(|(commit, undoes)| Save {
                        flake: dir.to_path_buf(),
                        host: target.host.to_string(),
                        commit,
                        system: None,
                        undoes: Some(undoes.clone()),
                    }),
            );
        }

        Ok(())
    }

    fn keep(&self, root: &Path, target: &Target, start: &OlderStart) -> Result<(), Stop> {
        let profile = system_profile(root);
        let id = start.generation;

        if profile
            .canonicalize()
            .is_ok_and(|system| system == start.system)
        {
            return Ok(());
        }

        if is_stand_in(root) {
            self.console().log(format!(
                "Generation {id} is only recorded, so it does not become the default."
            ));
            return Ok(());
        }

        let kept = generation_by_id(&profile, id).map_or(Outcome::Failed, |generation| {
            System::from(target.kind).activate_generation(self, &generation, Mode::Boot)
        });

        match kept {
            Outcome::Succeeded => Ok(()),
            Outcome::Cancelled => Err(Stop::Cancelled),
            Outcome::Failed => Err(Stop::Because(format!(
                "Generation {id} did not become the default at boot, so nothing was undone. The Console says why."
            ))),
        }
    }

    /// The new commits, in the order of `commits`.
    fn revert(
        &self,
        dir: &Path,
        commits: &[String],
        files: &[String],
    ) -> Result<Vec<String>, Stop> {
        let context = self.nix().context();
        let repository = Repository::at(context, dir);
        let head = repository
            .commit("HEAD")
            .ok_or_else(|| because(&Refusal::Silent))?;

        let options = identity(context, dir);
        let args: Vec<&str> = options
            .iter()
            .map(String::as_str)
            .chain(["revert", "--no-edit"])
            .chain(commits.iter().map(String::as_str))
            .collect();

        self.git(dir, &args, String::new).map_err(|stop| {
            let reason = self.take_back(dir, &head, commits, files);

            match stop {
                Stop::Cancelled => Stop::Cancelled,
                Stop::Because(_) => Stop::Because(reason),
            }
        })?;

        Ok(repository.hashes_since(&head).unwrap_or_default())
    }

    /// Leaves the files as they were before the revert, and says why it stopped.
    fn take_back(&self, dir: &Path, head: &str, commits: &[String], files: &[String]) -> String {
        // A cancelled run would stop these commands as well.
        let context = self.nix().context().with_cancel(CancelToken::new());
        let repository = Repository::at(&context, dir);
        let reason = stopped_by(repository, head, commits);

        if self.clean_up(&context, dir, files) {
            reason
        } else {
            format!(
                "{reason} Git could not put the files back. Run git status in a terminal to see what is left."
            )
        }
    }

    fn clean_up(&self, context: &Context, dir: &Path, files: &[String]) -> bool {
        let repository = Repository::at(context, dir);

        let args: Vec<OsString> = if repository.is_unfinished() == Some(true) {
            ["revert", "--abort"].map(arg).into()
        } else {
            // A commit that could not be signed leaves its files staged, and git no revert to abort.
            // They had no other changes before.
            let Some(left) = repository.uncommitted() else {
                return false;
            };

            let left: Vec<OsString> = left
                .iter()
                .filter(|change| files.contains(&change.file))
                .map(|change| arg(format!(":(top,literal){}", change.file)))
                .collect();

            if left.is_empty() {
                return true;
            }

            ["restore", "--source=HEAD", "--staged", "--worktree", "--"]
                .map(arg)
                .into_iter()
                .chain(left)
                .collect()
        };

        self.console().log(echo("git".as_ref(), &args));
        let args = [arg("-C"), arg(dir)].into_iter().chain(args);

        context
            .command("git", args, ABORT_TIMEOUT)
            .is_ok_and(|done| done.success())
    }
}

fn because(refusal: &Refusal) -> Stop {
    Stop::Because(refusal.to_string())
}

/// The files that `commits` changed. Fails when a revert of them cannot work, or could touch other work.
fn check(repository: Repository<'_>, commits: &[String]) -> Result<Vec<String>, Refusal> {
    repository.check().map_err(Refusal::Repository)?;

    if repository.is_unfinished().ok_or(Refusal::Silent)? {
        return Err(Refusal::Unfinished);
    }

    let mut files = Vec::new();

    for commit in commits {
        let is_hash = commit.chars().all(|ch| ch.is_ascii_hexdigit());
        let parents = is_hash.then(|| repository.parents_of(commit)).flatten();

        match parents.ok_or_else(|| Refusal::Unknown(commit.clone()))? {
            0 => return Err(Refusal::First(commit.clone())),
            1 => {}
            _ => return Err(Refusal::Merge(commit.clone())),
        }

        if repository
            .distance_of(commit)
            .is_none_or(|distance| distance.ahead > 0)
        {
            return Err(Refusal::LeftBehind(commit.clone()));
        }

        files.extend(repository.files_of(commit).ok_or(Refusal::Silent)?);
    }

    files.sort_unstable();
    files.dedup();

    let changes = repository.uncommitted().ok_or(Refusal::Silent)?;
    let named = |wanted: &dyn Fn(&&drakeflake_git::Uncommitted) -> bool| -> Vec<String> {
        let found = changes.iter().filter(wanted);
        found.map(|change| change.file.clone()).collect()
    };

    let own = named(&|change| files.contains(&change.file));
    if !own.is_empty() {
        return Err(Refusal::Uncommitted(own));
    }

    let staged = named(&|change| change.staged);
    if staged.is_empty() {
        Ok(files)
    } else {
        Err(Refusal::Staged(staged))
    }
}

fn stopped_by(repository: Repository<'_>, head: &str, commits: &[String]) -> String {
    let conflicts = repository.conflicts();
    let Some(commit) = repository
        .commit("REVERT_HEAD")
        .filter(|_| !conflicts.is_empty())
    else {
        return "Git did not undo the save, and no file was changed. The Console says why."
            .to_owned();
    };

    let ours = repository.hashes_since(head).unwrap_or_default();
    let mut later = repository.later_changes(&commit, &conflicts);
    later.retain(|found| !commits.contains(&found.hash) && !ours.contains(&found.hash));

    Refusal::Conflict {
        files: conflicts,
        later,
    }
    .to_string()
}

fn files_changed(context: &Context, dir: &Path, commits: &[String]) -> Result<Review, Refusal> {
    let repository = Repository::at(context, dir);
    check(repository, commits)?;
    let mut texts: BTreeMap<String, (String, String)> = BTreeMap::new();

    for commit in commits {
        let before = format!("{commit}^");

        for file in repository.files_of(commit).ok_or(Refusal::Silent)? {
            let undone = repository.text_at(&before, &file);

            texts
                .entry(file)
                .and_modify(|(_, after)| after.clone_from(&undone))
                .or_insert_with_key(|file| (repository.text_at(commit, file), undone));
        }
    }

    let files = texts
        .into_iter()
        .filter(|(_, (now, after))| now != after)
        .map(|(file, (now, after))| FileChange::unchecked(context, file, now, after))
        .collect::<Result<_, _>>()
        .map_err(Refusal::Diff)?;

    Ok(Review {
        commits: commits.to_vec(),
        files,
    })
}

pub fn review(hub: &Arc<Hub>, commits: Vec<String>) -> Ticket {
    hub.ask_about_target(
        "rescue-review",
        move |job, target| {
            let dir = target.local_dir().ok_or(Refusal::NotLocal)?;
            files_changed(job.nix.context(), &dir, &commits)
        },
        |mail, reply| mail.rescue.post(RescueMsg::Review(reply)),
    )
}

/// `commits` are the reviewed ones, the newest first.
pub fn start(hub: &Arc<Hub>, start: OlderStart, commits: Vec<String>) -> Result<(), HubError> {
    let target = hub.target().ok_or(HubError::NoTarget)?;
    let dir = changeset::flake_folder(hub)?;

    hub.spawn_exclusive(Operation::UndoSave, move |run| {
        let (outcome, ended) = match run.keep_and_undo(&target, &dir, &start, &commits) {
            Ok(()) => (Outcome::Succeeded, Ok(())),
            Err(Stop::Cancelled) => (Outcome::Cancelled, Err(String::new())),
            Err(Stop::Because(reason)) => {
                run.console().error(reason.clone());
                (Outcome::Failed, Err(reason))
            }
        };

        run.mail().rescue.post(RescueMsg::Undone(ended));
        outcome
    })
}

#[cfg(test)]
mod tests;
