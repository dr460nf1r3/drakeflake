//! Generated files are left out of the keys so an Apply does not rebuild the option index.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use drakeflake_exec::{Context, SHORT_TIMEOUT};
use drakeflake_fs::{fnv1a, fnv1a_from};

use crate::expr::EVAL_VERSION;
use crate::flake_target::{SystemKind, Target, local_flake_dir};
use crate::nix::Nix;

const FILE_LIMIT: usize = 20_000;

/// A remote flake has no files to hash, so its content hash keys the index.
#[must_use = "hashing the sources is wasted if the key is dropped"]
pub fn option_index_key(
    nix: &Nix,
    target: &Target,
    generated: &[PathBuf],
    content_hash: Option<&str>,
) -> Option<String> {
    if let Some(dir) = target.local_dir().and_then(|dir| dir.canonicalize().ok()) {
        let (files, hash) = source_hash(nix.context(), &dir, generated);

        let key = format!(
            "index v{EVAL_VERSION} {}:{} {files} files {hash:016x}",
            target.kind.as_str(),
            target.host
        );

        log::debug!("option index key of {}: {key}", dir.display());
        return Some(key);
    }

    let key = format!(
        "index v{EVAL_VERSION} {}:{} nar {}",
        target.kind.as_str(),
        target.host,
        content_hash?
    );

    log::debug!("option index key of {}: {key}", target.flake.trim());
    Some(key)
}

/// The list is ordered by this machine's kind, so that is part of the key too.
#[must_use = "hashing the sources is wasted if the key is dropped"]
pub fn hosts_key(exec: &Context, flake: &str, generated: &[PathBuf]) -> Option<String> {
    let dir = local_flake_dir(flake)?.canonicalize().ok()?;
    let (files, hash) = source_hash(exec, &dir, generated);

    let key = format!(
        "hosts v{EVAL_VERSION} {} {files} files {hash:016x}",
        SystemKind::native().as_str()
    );

    log::debug!("host list key of {}: {key}", dir.display());
    Some(key)
}

fn source_hash(exec: &Context, dir: &Path, generated: &[PathBuf]) -> (usize, u64) {
    let excluded: Vec<PathBuf> = generated
        .iter()
        .map(|path| path.canonicalize().unwrap_or_else(|_| path.clone()))
        .collect();

    let mut files: Vec<PathBuf> = flake_files(exec, dir)
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "nix"))
        .filter(|path| {
            let full = dir.join(path);
            !excluded.iter().any(|skip| full.starts_with(skip))
        })
        .collect();

    files.sort();

    let lock = match std::fs::read(dir.join("flake.lock")) {
        Ok(lock) => lock,
        Err(error) => {
            log::warn!("cannot read {}: {error}", dir.join("flake.lock").display());
            Vec::from(b"drakeflake-unreadable-flake-lock")
        }
    };

    let hash = files.iter().fold(fnv1a(&lock), |hash, file| {
        let content = match std::fs::read(dir.join(file)) {
            Ok(content) => content,
            Err(error) => {
                log::warn!("cannot read {}: {error}", dir.join(file).display());
                Vec::from(b"drakeflake-unreadable-file")
            }
        };

        let parts: [&[u8]; 4] = [file.as_os_str().as_encoded_bytes(), &[0], &content, &[0]];
        parts
            .iter()
            .fold(hash, |hash, bytes| fnv1a_from(hash, bytes))
    });

    (files.len(), hash)
}

fn flake_files(exec: &Context, dir: &Path) -> Vec<PathBuf> {
    let tracked = exec
        .probe(
            "git",
            [
                OsStr::new("-C"),
                dir.as_os_str(),
                OsStr::new("ls-files"),
                OsStr::new("-z"),
                OsStr::new("--cached"),
            ],
            SHORT_TIMEOUT,
        )
        .ok()
        .filter(drakeflake_exec::Captured::success);

    if let Some(captured) = tracked {
        return captured
            .stdout()
            .split('\0')
            .filter(|name| !name.is_empty())
            .map(PathBuf::from)
            .collect();
    }

    log::debug!("{} is not a git checkout. Listing its files", dir.display());
    walk_files(dir)
}

fn walk_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut queue = vec![PathBuf::new()];

    while let Some(relative) = queue.pop() {
        let Ok(entries) = std::fs::read_dir(dir.join(&relative)) else {
            continue;
        };

        for entry in entries.flatten() {
            if files.len() >= FILE_LIMIT {
                log::debug!(
                    "{} has over {FILE_LIMIT} files. Only those are hashed",
                    dir.display()
                );
                return files;
            }

            let name = entry.file_name();
            let kind = entry.file_type();

            if name == ".git" {
                continue;
            }

            let Ok(kind) = kind else {
                continue;
            };

            if kind.is_dir() {
                queue.push(relative.join(&name));
                continue;
            }

            #[expect(
                clippy::filetype_is_file,
                reason = "only regular files are hashed: a FIFO would block and symlinks stay unfollowed"
            )]
            let regular = kind.is_file();

            if regular {
                files.push(relative.join(&name));
            }
        }
    }

    files
}

#[cfg(test)]
mod tests;
