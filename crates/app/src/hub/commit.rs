mod message;
mod repo;
#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use drakeflake_flake::Target;
use drakeflake_plan::{ManagedState, WritePlan, has_generated_header};
use message::{COMMIT_SUBJECT, commit_body};
use repo::{
    Repository, commit_staged, ensure_repository, head_lock, head_text, in_repository, is_tracked,
    stage_all, stage_files, worktree_lock,
};

use super::operations::{Exclusive, Logged};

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

    let (staged, new_lock) = match scope {
        Scope::Folder => (stage_all(context, dir), worktree_lock(dir)),
        Scope::Written(applied) => {
            let lock = dir.join("flake.lock");
            let lock_changed = read_lock_bytes(&lock) != prepared.lock;
            let mut files: Vec<&Path> = applied.write.keys().map(PathBuf::as_path).collect();

            if lock_changed {
                files.push(&lock);
            }

            let new_lock = if lock_changed {
                worktree_lock(dir)
            } else {
                old_lock.clone()
            };

            let mut removed = applied.remove.clone();
            removed.extend(uncommitted_removals(run, dir, &applied.entry));

            (stage_files(context, dir, &files, &removed), new_lock)
        }
    };

    let mut body = commit_body(previous, plan, old_lock.as_deref(), new_lock.as_deref());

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

    if body.is_empty() {
        body = staged
            .iter()
            .map(|file| format!("- {} updated", file.to_string_lossy()))
            .collect::<Vec<_>>()
            .join("\n");
    }

    let paths = match scope {
        Scope::Folder => vec![OsString::from(".")],
        Scope::Written(_) => staged,
    };

    _ = commit_logged(run, dir, &body, &paths);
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
    let summary =
        commit_staged(run.nix().context(), dir, COMMIT_SUBJECT, body, paths).map_err(|error| {
            run.console()
                .warn(format!("Automatic commit failed: {error}"));
            Logged
        })?;

    run.console()
        .log(format!("Committed the changes ({summary})"));
    run.record_commit(summary);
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

    if !in_repository(context, dir) {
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
    );

    commit_file(run, dir, &dir.join("flake.lock"), &body)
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
