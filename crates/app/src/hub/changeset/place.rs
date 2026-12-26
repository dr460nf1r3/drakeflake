use std::fs::File;
use std::io::{ErrorKind, Write as _};
use std::path::{Component, Path};

use drakeflake_exec::Context;
use drakeflake_flake::git_root;
use rustix::fs::{Access, access};

use super::super::commit::stage_files;
use super::FileError;
use super::inside::{Inside, inside, is_nix};

/// The one file without Nix that a change can create.
pub const ENVRC: &str = ".envrc";

/// Turns the text `from` of a file into `to`, and changes nothing when the file holds another one.
/// An empty text stands for no file.
pub fn put(
    exec: &Context,
    dir: &Path,
    file: &str,
    (from, to): (&str, &str),
) -> Result<(), FileError> {
    if from.is_empty() {
        return create(exec, &new_file(dir, file)?, to);
    }

    let file = existing(dir, file)?;

    if file.read()? != from {
        return Err(FileError::Edited);
    }

    if to.is_empty() {
        std::fs::remove_file(&file.path).map_err(FileError::other)?;
        untrack(exec, &file.path);
        return Ok(());
    }

    drakeflake_fs::atomic_write(&file.path, to).map_err(FileError::other)
}

/// Takes the note of a removed file out of git, which `git add --intent-to-add` made.
pub fn untrack(exec: &Context, path: &Path) {
    let Some(folder) = path.parent().filter(|folder| git_root(folder).is_some()) else {
        return;
    };

    if let Err(error) = stage_files(exec, folder, &[], &[path.to_path_buf()]) {
        log::warn!("git still knows {}: {error}", path.display());
    }
}

/// `file` has to be relative, and nothing may have its name yet, not even a broken link.
pub fn new_file(dir: &Path, file: &str) -> Result<Inside, FileError> {
    let relative = Path::new(file);

    let is_plain = !file.is_empty()
        && relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)));

    if !is_plain {
        return Err(FileError::Outside(file.to_owned()));
    }

    if !is_nix(relative) && file != ENVRC {
        return Err(FileError::NotAFile(file.to_owned()));
    }

    let missing = |source| FileError::Missing {
        file: file.to_owned(),
        source,
    };

    let root = dir.canonicalize().map_err(missing)?;
    let path = root.join(relative);
    let folder = path.parent().unwrap_or(&root);

    if !folder.canonicalize().map_err(missing)?.starts_with(&root) {
        return Err(FileError::Outside(file.to_owned()));
    }

    if path.symlink_metadata().is_ok() {
        return Err(FileError::Exists(file.to_owned()));
    }

    if access(folder, Access::WRITE_OK).is_err() {
        return Err(FileError::ReadOnly(file.to_owned()));
    }

    Ok(Inside {
        name: file.to_owned(),
        path,
    })
}

fn create(exec: &Context, file: &Inside, text: &str) -> Result<(), FileError> {
    // Never over a file that appeared since the check.
    let mut created = File::create_new(&file.path).map_err(|error| {
        if error.kind() == ErrorKind::AlreadyExists {
            FileError::Exists(file.name.clone())
        } else {
            FileError::other(error)
        }
    })?;

    let written = created
        .write_all(text.as_bytes())
        .and_then(|()| created.sync_all())
        .map_err(FileError::other)
        .and_then(|()| track(exec, &file.path));

    if written.is_err()
        && let Err(error) = std::fs::remove_file(&file.path)
    {
        log::warn!("{} stays: {error}", file.path.display());
    }

    written
}

/// Nix does not see a new file of a repository otherwise. It never reads the others, and git
/// refuses those that it ignores.
fn track(exec: &Context, path: &Path) -> Result<(), FileError> {
    if is_nix(path) && git_root(path).is_some() {
        drakeflake_file::git_track(exec, path).map_err(FileError::other)
    } else {
        Ok(())
    }
}

fn existing(dir: &Path, file: &str) -> Result<Inside, FileError> {
    if file != ENVRC {
        return inside(dir, Path::new(file));
    }

    let path = dir.join(file);

    if path.symlink_metadata().is_ok_and(|meta| meta.is_file()) {
        Ok(Inside {
            name: file.to_owned(),
            path,
        })
    } else {
        Err(FileError::NotAFile(file.to_owned()))
    }
}

#[cfg(test)]
mod tests;
