use core::time::Duration;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

use drakeflake_exec::Context;

const GIT_TIMEOUT: Duration = Duration::from_secs(20);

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
    let mut files = git_files(exec, dir, extension).unwrap_or_else(|| {
        let mut found = Vec::new();
        walk(dir, extension, &mut found);
        found
    });

    files.sort();
    files.truncate(MAX_FILES);
    files
}

fn git_files(exec: &Context, dir: &Path, extension: Option<&str>) -> Option<Vec<PathBuf>> {
    let pattern = extension.map_or_else(|| "*".to_owned(), |extension| format!("*.{extension}"));

    let captured = exec
        .probe(
            "git",
            [
                OsStr::new("-C"),
                dir.as_os_str(),
                OsStr::new("ls-files"),
                OsStr::new("-z"),
                OsStr::new("--cached"),
                OsStr::new("--others"),
                OsStr::new("--exclude-standard"),
                OsStr::new("--deduplicate"),
                OsStr::new("--"),
                OsStr::new(&pattern),
            ],
            GIT_TIMEOUT,
        )
        .ok()
        .filter(drakeflake_exec::Captured::success)?;

    Some(
        captured
            .stdout_bytes()
            .split(|byte| *byte == 0)
            .filter(|name| !name.is_empty())
            .map(|name| dir.join(OsStr::from_bytes(name)))
            .filter(|path| path.is_file())
            .collect(),
    )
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
