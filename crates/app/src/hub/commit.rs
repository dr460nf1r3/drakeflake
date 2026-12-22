mod message;
mod repo;
#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use drakeflake_flake::Target;
use drakeflake_plan::{ManagedState, WritePlan};
use message::{COMMIT_SUBJECT, commit_body};
use repo::{
    Repository, commit_staged, ensure_repository, head_lock, stage_all, stage_files, worktree_lock,
};

use super::operations::Exclusive;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Prepared {
    pub dir: Option<PathBuf>,
    pub created_repository: bool,
    pub lock: Option<Vec<u8>>,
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

            (stage_files(context, dir, &files, &applied.remove), new_lock)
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

    match commit_staged(context, dir, COMMIT_SUBJECT, &body, &paths) {
        Ok(summary) => {
            run.console()
                .log(format!("Committed the changes ({summary})"));
            run.record_commit(summary);
        }
        Err(error) => run
            .console()
            .warn(format!("Automatic commit failed: {error}")),
    }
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
