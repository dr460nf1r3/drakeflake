#[cfg(test)]
mod tests;

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use drakeflake_fs::{NewFile, sibling, stage};
use drakeflake_plan::ValidatedPlan;
use log::{debug, warn};

struct Staged<'a> {
    path: &'a Path,
    temp: PathBuf,
    parent: PathBuf,
}

struct SetAside<'a> {
    path: &'a Path,
    backup: PathBuf,
}

/// Entry last, so a failure before the last swap leaves the files as they were.
pub fn apply_direct(plan: &ValidatedPlan) -> io::Result<()> {
    let mut staged = Vec::new();

    for (path, text) in plan.ordered_writes() {
        if let Err(err) = stage_next(path, text, &mut staged) {
            discard(&staged);
            return Err(err);
        }
    }

    commit(&staged, plan.removals())
}

/// Removals are only renamed until every write landed, so a failure on either side undoes both.
fn commit(staged: &[Staged<'_>], removals: &[PathBuf]) -> io::Result<()> {
    let removed = match set_aside(removals) {
        Ok(removed) => removed,
        Err(err) => {
            discard(staged);
            return Err(err);
        }
    };

    if let Err(err) = swap_all(staged) {
        put_back(&removed);
        return Err(err);
    }

    // A folder goes only when a file in it was removed, so an absent target never takes a folder with it.
    for item in &removed {
        if let Err(err) = fs::remove_file(&item.backup) {
            warn!(
                "removed {}, but its set-aside copy {} stays: {err}",
                item.path.display(),
                item.backup.display()
            );
            continue;
        }

        debug!("removed {}", item.path.display());

        if let Some(parent) = item.path.parent() {
            fs::remove_dir(parent).ok();
        }
    }

    Ok(())
}

fn set_aside(paths: &[PathBuf]) -> io::Result<Vec<SetAside<'_>>> {
    let mut removed = Vec::new();

    for path in paths {
        let backup = sibling(path, "old");

        match fs::rename(path, &backup) {
            Ok(()) => removed.push(SetAside { path, backup }),
            Err(err) if err.kind() == ErrorKind::NotFound => {}
            Err(err) => {
                put_back(&removed);
                return Err(err);
            }
        }
    }

    Ok(removed)
}

fn put_back(removed: &[SetAside<'_>]) {
    for item in removed.iter().rev() {
        if let Err(err) = fs::rename(&item.backup, item.path) {
            warn!("cannot restore {}: {err}", item.path.display());
        }
    }
}

fn stage_next<'a>(path: &'a Path, text: &str, staged: &mut Vec<Staged<'a>>) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let temp = stage(path, text, NewFile::Readable)?;
    debug!("staged {} as {}", path.display(), temp.display());
    let parent = path
        .parent()
        .map_or_else(|| PathBuf::from("/"), Path::to_path_buf)
        .canonicalize()?;

    staged.push(Staged { path, temp, parent });

    Ok(())
}

fn swap_all(staged: &[Staged<'_>]) -> io::Result<()> {
    let mut done: Vec<Option<PathBuf>> = Vec::new();

    for item in staged {
        match swap(item) {
            Ok(backup) => done.push(backup),
            Err(err) => {
                restore(staged, &done);
                discard(staged);
                return Err(err);
            }
        }
    }

    for backup in done.iter().flatten() {
        if let Err(err) = fs::remove_file(backup) {
            warn!("the previous file stays as {}: {err}", backup.display());
        }
    }

    Ok(())
}

fn swap(item: &Staged<'_>) -> io::Result<Option<PathBuf>> {
    check_parent_unchanged(item)?;
    check_not_symlink(item.path)?;

    let backup = sibling(item.path, "old");

    // A hard link keeps the target in place until the rename replaces it.
    let kept = match fs::hard_link(item.path, &backup) {
        Ok(()) => true,
        Err(err) if err.kind() == ErrorKind::NotFound => false,
        Err(_) => match fs::rename(item.path, &backup) {
            Ok(()) => true,
            Err(err) if err.kind() == ErrorKind::NotFound => false,
            Err(err) => return Err(err),
        },
    };

    match fs::rename(&item.temp, item.path) {
        Ok(()) => Ok(kept.then_some(backup)),
        Err(err) => {
            if kept {
                if let Err(undo) = fs::rename(&backup, item.path) {
                    warn!("cannot restore {}: {undo}", item.path.display());
                }

                // Renaming one hard link onto the other leaves both in place.
                fs::remove_file(&backup).ok();
            }

            Err(err)
        }
    }
}

fn restore(staged: &[Staged<'_>], done: &[Option<PathBuf>]) {
    for (item, backup) in staged.iter().zip(done).rev() {
        let undone = backup.as_ref().map_or_else(
            || fs::remove_file(item.path),
            |kept| fs::rename(kept, item.path),
        );

        if let Err(err) = undone {
            warn!("cannot restore {}: {err}", item.path.display());
        }
    }
}

/// Stops a directory swapped for a symlink in between from redirecting the write.
fn check_parent_unchanged(item: &Staged<'_>) -> io::Result<()> {
    let now = item.parent.canonicalize()?;

    if now != item.parent {
        return Err(io::Error::other(format!(
            "{} changed since staging",
            item.parent.display()
        )));
    }

    Ok(())
}

/// The target must not be a symlink, or the rename would replace the link target and bypass validation.
fn check_not_symlink(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()) {
        return Err(io::Error::other(format!("{} is a symlink", path.display())));
    }

    Ok(())
}

fn discard(staged: &[Staged<'_>]) {
    for item in staged {
        fs::remove_file(&item.temp).ok();
    }
}
