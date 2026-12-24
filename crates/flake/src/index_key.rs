//! Generated files are left out of the keys so an Apply does not rebuild the option index.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use drakeflake_exec::{Context, SHORT_TIMEOUT};
use drakeflake_fs::{fnv1a, fnv1a_from};

use crate::expr::EVAL_VERSION;
use crate::flake_target::{SystemKind, Target, git_root, local_flake_dir};
use crate::nix::Nix;

const FILE_LIMIT: usize = 20_000;

/// What Nix itself can read as code or data. It has no parser for YAML, the usual format of
/// encrypted secrets, so an edited secret does not rebuild the index.
const SOURCE_EXTENSIONS: [&str; 4] = ["nix", "json", "toml", "lock"];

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

    let (base, listed) = flake_files(exec, dir);

    let mut files: Vec<PathBuf> = listed
        .into_iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|ext| SOURCE_EXTENSIONS.iter().any(|known| ext == *known))
        })
        .filter(|path| {
            let full = base.join(path);

            // Git lists a file removed by a save until the next commit, but Nix no longer sees it.
            full.symlink_metadata().is_ok() && !excluded.iter().any(|skip| full.starts_with(skip))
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
        let content = match std::fs::read(base.join(file)) {
            Ok(content) => content,
            Err(error) => {
                log::warn!("cannot read {}: {error}", base.join(file).display());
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

/// The files and the folder they are relative to: the whole repository, since a flake in a
/// subfolder can import files above it.
fn flake_files<'a>(exec: &Context, dir: &'a Path) -> (&'a Path, Vec<PathBuf>) {
    let root = git_root(dir).unwrap_or(dir);

    let tracked = exec
        .probe(
            "git",
            [
                OsStr::new("-C"),
                root.as_os_str(),
                OsStr::new("ls-files"),
                OsStr::new("-z"),
                OsStr::new("--cached"),
            ],
            SHORT_TIMEOUT,
        )
        .ok()
        .filter(drakeflake_exec::Captured::success);

    if let Some(captured) = tracked {
        let files = captured
            .stdout()
            .split('\0')
            .filter(|name| !name.is_empty())
            .map(PathBuf::from)
            .collect();

        return (root, files);
    }

    log::debug!("{} is not a git checkout. Listing its files", dir.display());
    (dir, walk_files(dir))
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
