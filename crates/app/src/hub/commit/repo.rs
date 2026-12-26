#[cfg(test)]
mod tests;

use core::fmt;
use core::time::Duration;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt as _;
use std::path::{Path, PathBuf};

use drakeflake_exec::{Captured, Context, ExecError, LONG_TIMEOUT};
use drakeflake_file::resolve_existing;
use drakeflake_flake::lock::{LockedInput, parse_lock, read_lock};
use drakeflake_git::RepositoryError;

use crate::hub::argv::arg;

const GIT_TIMEOUT: Duration = Duration::from_secs(20);

const SHORT_HASH: usize = 7;

const FALLBACK_NAME: &str = "DrakeFlake";

#[derive(Debug)]
pub enum GitError {
    Run(ExecError),
    Failed { code: Option<i32>, stderr: String },
}

impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Run(error) => error.fmt(f),
            Self::Failed { code, stderr } => {
                match code {
                    Some(code) => write!(f, "git exited with code {code}")?,
                    None => f.write_str("git was stopped by a signal")?,
                }

                if stderr.is_empty() {
                    Ok(())
                } else {
                    write!(f, ": {stderr}")
                }
            }
        }
    }
}

impl core::error::Error for GitError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Run(error) => Some(error),
            Self::Failed { code: _, stderr: _ } => None,
        }
    }
}

impl GitError {
    fn failed(captured: &Captured) -> Self {
        Self::Failed {
            code: captured.code(),
            stderr: captured.stderr().trim().to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repository {
    Existing,
    Created,
}

pub fn ensure_repository(exec: &Context, dir: &Path) -> Result<Repository, GitError> {
    match drakeflake_git::Repository::at(exec, dir).check() {
        Ok(()) => Ok(Repository::Existing),
        Err(RepositoryError::NoRepository) => {
            let created = exec
                .command("git", git_in(dir, &["init", "-q"]), GIT_TIMEOUT)
                .map_err(GitError::Run)?;

            if created.success() {
                log::info!("created a git repository in {}", dir.display());
                Ok(Repository::Created)
            } else {
                Err(GitError::failed(&created))
            }
        }
        Err(RepositoryError::Run(error)) => Err(GitError::Run(error)),
        Err(RepositoryError::Refused(answer) | RepositoryError::Git(answer)) => {
            Err(GitError::failed(&answer))
        }
    }
}

/// Staged counts as tracked. A file outside of `dir` does not.
pub fn is_tracked(exec: &Context, dir: &Path, file: &Path) -> bool {
    relative_inside(dir, core::iter::once(file))
        .pop()
        .is_some_and(|file| {
            drakeflake_git::Repository::at(exec, dir)
                .tracks(&file)
                .unwrap_or(false)
        })
}

pub fn stage_all(exec: &Context, dir: &Path) -> Result<Vec<OsString>, GitError> {
    let folder = [arg(".")];
    run_git(exec, &git_paths(dir, &["add", "-A"], &folder))?;
    staged_names(exec, dir, &folder)
}

pub fn stage_files(
    exec: &Context,
    dir: &Path,
    written: &[&Path],
    removed: &[PathBuf],
) -> Result<Vec<OsString>, GitError> {
    let written = relative_inside(dir, written.iter().copied());
    let removed = relative_inside(dir, removed.iter().map(PathBuf::as_path));

    if !written.is_empty() {
        run_git(exec, &git_paths(dir, &["add"], &written))?;
    }

    if !removed.is_empty() {
        run_git(
            exec,
            &git_paths(dir, &["rm", "--cached", "--ignore-unmatch", "-q"], &removed),
        )?;
    }

    let touched: Vec<OsString> = written.into_iter().chain(removed).collect();
    if touched.is_empty() {
        return Ok(Vec::new());
    }

    staged_names(exec, dir, &touched)
}

fn relative_inside<'a>(dir: &Path, files: impl Iterator<Item = &'a Path>) -> Vec<OsString> {
    let root = resolve_existing(dir);

    files
        .filter_map(|file| {
            let relative = resolve_existing(file).strip_prefix(&root).ok().map(arg);
            if relative.is_none() {
                log::debug!(
                    "not committing {}: outside {}",
                    file.display(),
                    dir.display()
                );
            }

            relative
        })
        .collect()
}

fn staged_names(exec: &Context, dir: &Path, paths: &[OsString]) -> Result<Vec<OsString>, GitError> {
    let staged = run_git(
        exec,
        &git_paths(
            dir,
            &[
                "diff",
                "--cached",
                "--name-only",
                // Else a removed part and its new place count as one file, and the old one stays at HEAD.
                "--no-renames",
                "-z",
                "--relative",
            ],
            paths,
        ),
    )?;

    Ok(staged
        .stdout_bytes()
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| OsString::from_vec(name.to_vec()))
        .collect())
}

fn run_git(exec: &Context, args: &[OsString]) -> Result<Captured, GitError> {
    run_git_within(exec, args, GIT_TIMEOUT)
}

fn run_git_within(
    exec: &Context,
    args: &[OsString],
    timeout: Duration,
) -> Result<Captured, GitError> {
    let captured = exec.command("git", args, timeout).map_err(GitError::Run)?;

    if captured.success() {
        Ok(captured)
    } else {
        Err(GitError::failed(&captured))
    }
}

/// The short hash of the new commit. Git's own summary names the branch and changes with its language.
pub fn commit_staged(
    exec: &Context,
    dir: &Path,
    subject: &str,
    body: &str,
    paths: &[OsString],
) -> Result<String, GitError> {
    let mut args = git_in(dir, &["--literal-pathspecs"]);
    args.extend(identity(exec, dir).iter().map(arg));
    args.extend(["commit", "-m", subject, "-m", body, "--"].map(arg));
    args.extend(paths.iter().cloned());

    // Hooks may build the flake, and signing may ask for a passphrase.
    run_git_within(exec, &args, LONG_TIMEOUT)?;

    let mut commit = drakeflake_git::Repository::at(exec, dir)
        .commit("HEAD")
        .unwrap_or_else(|| "HEAD".to_owned());

    commit.truncate(SHORT_HASH);
    Ok(commit)
}

fn git_paths(dir: &Path, rest: &[&str], paths: &[OsString]) -> Vec<OsString> {
    let mut args = git_in(dir, &["--literal-pathspecs"]);
    args.extend(rest.iter().map(arg));
    args.push(arg("--"));
    args.extend(paths.iter().cloned());
    args
}

fn git_in(dir: &Path, rest: &[&str]) -> Vec<OsString> {
    [arg("-C"), arg(dir)]
        .into_iter()
        .chain(rest.iter().map(arg))
        .collect()
}

/// The options with a name and an address for a commit, where git has none.
pub fn identity(exec: &Context, dir: &Path) -> Vec<String> {
    let repository = drakeflake_git::Repository::at(exec, dir);
    let configured = |key: &str| repository.setting(key).is_some();

    fallback_identity(
        configured("user.name"),
        configured("user.email"),
        drakeflake_flake::local_hostname(exec).as_deref(),
    )
}

fn fallback_identity(has_name: bool, has_email: bool, host: Option<&str>) -> Vec<String> {
    let mut options = Vec::new();

    if !has_name {
        options.extend(["-c".to_owned(), format!("user.name={FALLBACK_NAME}")]);
    }

    if !has_email {
        let host = host.filter(|host| !host.is_empty()).unwrap_or("localhost");
        options.extend(["-c".to_owned(), format!("user.email=drakeflake@{host}")]);
    }

    options
}

/// The committed text of `file`, `None` when it is not in the last commit.
#[must_use = "only reads the committed file, nothing is changed"]
pub fn head_text(exec: &Context, dir: &Path, file: &Path) -> Option<String> {
    let relative = relative_inside(dir, core::iter::once(file)).pop()?;
    drakeflake_git::Repository::at(exec, dir).committed_text(&relative)
}

#[must_use = "only reads the committed lock, nothing is changed"]
pub fn head_lock(exec: &Context, dir: &Path) -> Option<Vec<LockedInput>> {
    parse_lock(&head_text(exec, dir, &dir.join("flake.lock"))?)
        .inspect_err(|error| log::warn!("flake.lock at HEAD is not readable: {error}"))
        .ok()
}

#[must_use = "only reads the lock, nothing is changed"]
pub fn worktree_lock(dir: &Path) -> Option<Vec<LockedInput>> {
    read_lock(dir)
        .inspect_err(|error| log::warn!("commit message leaves out the lock: {error}"))
        .ok()
}
