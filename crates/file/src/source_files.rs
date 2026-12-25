use std::path::{Path, PathBuf};

use drakeflake_exec::Context;
use drakeflake_git::Repository;

/// More files than this are no config, and listing them would stall typing.
const MAX_FILES: usize = 5000;

/// Git's list where there is a repository, since Nix sees the flake through it.
#[must_use = "only lists files"]
pub fn nix_files(exec: &Context, dir: &Path) -> Vec<PathBuf> {
    files(exec, dir, Some("nix"))
}

#[must_use = "only lists files"]
pub fn all_files(exec: &Context, dir: &Path) -> Vec<PathBuf> {
    files(exec, dir, None)
}

fn files(exec: &Context, dir: &Path, extension: Option<&str>) -> Vec<PathBuf> {
    let listed = Repository::at(exec, dir).unignored_files(extension);

    let mut files = listed.map_or_else(
        || {
            let mut found = Vec::new();
            walk(dir, extension, &mut found);
            found
        },
        |listed| {
            listed
                .into_iter()
                .map(|file| dir.join(file))
                .filter(|path| path.is_file())
                .collect()
        },
    );

    files.sort();
    files.truncate(MAX_FILES);
    files
}

fn walk(dir: &Path, extension: Option<&str>, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        log::debug!("cannot list {} for the source search", dir.display());
        return;
    };

    for entry in entries.flatten() {
        if found.len() >= MAX_FILES {
            return;
        }

        let path = entry.path();
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        let Ok(kind) = entry.file_type() else {
            continue;
        };

        if hidden || kind.is_symlink() {
            continue;
        }

        if kind.is_dir() {
            walk(&path, extension, found);
            continue;
        }

        if extension.is_none_or(|wanted| path.extension().is_some_and(|own| own == wanted)) {
            found.push(path);
        }
    }
}

#[cfg(test)]
mod tests;
