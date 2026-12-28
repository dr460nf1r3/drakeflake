mod message;
mod pending;
mod repo;
mod saved;
#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use drakeflake_file::{ModuleKind, resolve_existing};
use drakeflake_flake::Target;
use drakeflake_plan::{WritePlan, has_generated_header};
use drakeflake_state::ManagedState;
use message::{COMMIT_SUBJECT, commit_body};
pub use pending::{PendingFile, PendingFiles};
use repo::{
    GitError, Repository, commit_staged, head_lock, head_text, is_tracked, stage_all, worktree_lock,
};
pub use repo::{ensure_repository, identity, stage_files};
pub use saved::commit_saved;

use super::operations::{Exclusive, Logged};
use super::rescue::record;
use super::system::module_kind;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Prepared {
    pub dir: Option<PathBuf>,
    pub created_repository: bool,
    pub lock: Option<Vec<u8>>,
}

/// Whether the flake sees a file, since it sees only what git knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileInGit {
    Committed,
    /// Tracked or staged, but not committed by this run.
    Known,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitResult {
    Committed,
    Unchanged,
    /// Automatic commits are off.
    Off,
    NoRepository,
    Failed,
}

#[derive(Debug, Clone, Copy)]
enum Scope<'a> {
    Folder,
    Written(&'a WritePlan),
}

impl Prepared {
    const fn scope<'a>(&self, written: &'a WritePlan) -> Scope<'a> {
        if self.created_repository {
            Scope::Folder
        } else {
            Scope::Written(written)
        }
    }
}

pub fn prepare(run: &Exclusive, target: &Target) -> Prepared {
    if !run.session().auto_commit() {
        return Prepared::default();
    }

    let Some(dir) = target.local_dir() else {
        log::debug!("automatic commit skipped: the flake is not local");
        return Prepared::default();
    };

    let context = run.nix().context();
    let lock = read_lock_bytes(&dir.join("flake.lock"));

    match ensure_repository(context, &dir) {
        Ok(Repository::Existing) => Prepared {
            dir: Some(dir),
            created_repository: false,
            lock,
        },
        Ok(Repository::Created) => {
            run.console()
                .log(format!("Created a git repository in {}", dir.display()));

            match stage_all(context, &dir) {
                Ok(_) => Prepared {
                    dir: Some(dir),
                    created_repository: true,
                    lock,
                },
                Err(error) => {
                    run.console()
                        .warn(format!("Cannot stage the flake in git: {error}"));
                    Prepared {
                        dir: None,
                        created_repository: true,
                        lock,
                    }
                }
            }
        }
        Err(error) => {
            run.console().warn(format!(
                "Automatic commit skipped, no git repository: {error}"
            ));
            Prepared::default()
        }
    }
}

pub fn commit_applied(
    run: &Exclusive,
    prepared: &Prepared,
    written: &WritePlan,
    previous: Option<&ManagedState>,
    plan: &ManagedState,
) {
    let Some(dir) = prepared.dir.as_deref() else {
        return;
    };

    let context = run.nix().context();
    let old_lock = head_lock(context, dir);
    let scope = prepared.scope(written);
    let mut pending = run.hub().pending_files().for_commit(run, dir, written);

    let (staged, new_lock) = match scope {
        Scope::Folder => (stage_all(context, dir), worktree_lock(dir)),
        Scope::Written(applied) => {
            let lock = dir.join("flake.lock");
            let changed = (read_lock_bytes(&lock) != prepared.lock).then_some(&lock);
            let new_lock = changed.map_or_else(|| old_lock.clone(), |_| worktree_lock(dir));
            let files = applied.write.keys().chain(&pending).chain(changed);

            (stage_written(run, dir, applied, files), new_lock)
        }
    };

    let kind = run
        .session()
        .target()
        .map(|target| module_kind(target.kind));

    let body = commit_body(
        previous,
        plan,
        old_lock.as_deref(),
        new_lock.as_deref(),
        kind.unwrap_or_default(),
    );

    let staged = match staged {
        Ok(staged) => staged,
        Err(error) => {
            run.console()
                .warn(format!("Automatic commit skipped, cannot stage: {error}"));
            return;
        }
    };

    if staged.is_empty() {
        log::debug!("automatic commit skipped: nothing changed");
        return;
    }

    let lines: Vec<String> = if body.is_empty() {
        staged.iter().map(updated).collect()
    } else {
        let root = resolve_existing(dir);
        let moved = pending
            .iter()
            .map(|file| updated(file.strip_prefix(&root).unwrap_or(file)));

        core::iter::once(body).chain(moved).collect()
    };

    let paths = match scope {
        Scope::Folder => vec![OsString::from(".")],
        Scope::Written(_) => staged,
    };

    if commit_logged(run, dir, &lines.join("\n"), &paths).is_ok() {
        record::committed(run, dir);
        pending.extend(written.write.keys().cloned());
        run.hub().pending_files().forget(&pending);
    }
}

fn stage_written<'a>(
    run: &Exclusive,
    dir: &Path,
    applied: &WritePlan,
    files: impl Iterator<Item = &'a PathBuf>,
) -> Result<Vec<OsString>, GitError> {
    let files: Vec<&Path> = files.map(PathBuf::as_path).collect();
    let mut removed = applied.remove.clone();
    removed.extend(uncommitted_removals(run, dir, &applied.entry));

    stage_files(run.nix().context(), dir, &files, &removed)
}

fn updated(file: impl AsRef<Path>) -> String {
    format!("- {} updated", file.as_ref().display())
}

/// Generated files that a save removed before its rebuild failed. Only the entry at HEAD still names them.
fn uncommitted_removals(run: &Exclusive, dir: &Path, entry: &Path) -> Vec<PathBuf> {
    let old = drakeflake_file::superseded_entry(entry, &run.session().saved_entries());

    core::iter::once(entry.to_path_buf())
        .chain(old)
        .filter_map(|entry| {
            let text = head_text(run.nix().context(), dir, &entry)?;
            has_generated_header(&text).then(|| {
                let parts = drakeflake_file::listed_parts(&entry, &text).unwrap_or_default();
                parts.into_iter().chain([entry])
            })
        })
        .flatten()
        .filter(|file| matches!(file.try_exists(), Ok(false)))
        .collect()
}

fn commit_logged(
    run: &Exclusive,
    dir: &Path,
    body: &str,
    paths: &[OsString],
) -> Result<(), Logged> {
    let commit =
        commit_staged(run.nix().context(), dir, COMMIT_SUBJECT, body, paths).map_err(|error| {
            run.console()
                .warn(format!("Automatic commit failed: {error}"));
            Logged
        })?;

    run.console()
        .log(format!("Committed the changes as {commit}."));
    run.record_commit(commit);
    Ok(())
}

/// Commits one file another program wrote into the flake, as the automatic commit of a save does.
/// Never creates a repository.
pub fn commit_written(run: &Exclusive, dir: &Path, file: &Path, body: &str) -> FileInGit {
    match commit_file(run, dir, file, body) {
        CommitResult::Committed => FileInGit::Committed,
        CommitResult::NoRepository => FileInGit::Unknown,
        CommitResult::Unchanged | CommitResult::Off | CommitResult::Failed => {
            if is_tracked(run.nix().context(), dir, file) {
                FileInGit::Known
            } else {
                FileInGit::Unknown
            }
        }
    }
}

fn commit_file(run: &Exclusive, dir: &Path, file: &Path, body: &str) -> CommitResult {
    let context = run.nix().context();

    if drakeflake_git::Repository::at(context, dir)
        .check()
        .is_err()
    {
        return CommitResult::NoRepository;
    }

    if !run.session().auto_commit() {
        return CommitResult::Off;
    }

    match stage_files(context, dir, &[file], &[]) {
        Ok(staged) if staged.is_empty() => CommitResult::Unchanged,
        Ok(staged) => match commit_logged(run, dir, body, &staged) {
            Ok(()) => CommitResult::Committed,
            Err(Logged) => CommitResult::Failed,
        },
        Err(error) => {
            run.console()
                .warn(format!("Automatic commit skipped, cannot stage: {error}"));
            CommitResult::Failed
        }
    }
}

/// Commits an updated flake.lock on its own, as [`commit_written`] does.
pub fn commit_lock(run: &Exclusive, dir: &Path) -> CommitResult {
    let body = commit_body(
        None,
        &ManagedState::default(),
        head_lock(run.nix().context(), dir).as_deref(),
        worktree_lock(dir).as_deref(),
        ModuleKind::default(),
    );

    let committed = commit_file(run, dir, &dir.join("flake.lock"), &body);

    if committed == CommitResult::Committed {
        record::committed(run, dir);
    }

    committed
}

/// A missing lock is normal. Any other read error is logged, since the lock then stays unstaged.
fn read_lock_bytes(lock: &Path) -> Option<Vec<u8>> {
    std::fs::read(lock)
        .inspect_err(|err| {
            if err.kind() != std::io::ErrorKind::NotFound {
                log::warn!("cannot read {}: {err}", lock.display());
            }
        })
        .ok()
}
