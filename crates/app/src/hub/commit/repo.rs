#[cfg(test)]
mod tests;

use core::fmt;
use core::time::Duration;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt as _;
use std::path::{Path, PathBuf};

use drakeflake_exec::{Captured, Context, ExecError, Invocation, LONG_TIMEOUT};
use drakeflake_file::{GitState, outside_work_tree, resolve_existing};
use drakeflake_flake::lock::{LockedInput, parse_lock, read_lock};

use crate::hub::argv::arg;

const GIT_TIMEOUT: Duration = Duration::from_secs(20);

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

/// `outside_work_tree` reads the English text, which git translates in other locales.
fn probe_work_tree(exec: &Context, dir: &Path) -> Result<Captured, ExecError> {
    let args = git_in(dir, &["rev-parse", "--is-inside-work-tree"]);

    exec.run(
        Invocation::new("git", args, GIT_TIMEOUT)
            .failure(log::Level::Debug)
            .env("LC_ALL", "C"),
    )
}

pub fn ensure_repository(exec: &Context, dir: &Path) -> Result<Repository, GitError> {
    let probe = probe_work_tree(exec, dir);

    match outside_work_tree(probe.as_ref(), dir) {
        None => Ok(Repository::Existing),
        Some(GitState::NotARepository) => {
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
        Some(_) => Err(probe.map_or_else(GitError::Run, |captured| GitError::failed(&captured))),
    }
}

pub fn in_repository(exec: &Context, dir: &Path) -> bool {
    outside_work_tree(probe_work_tree(exec, dir).as_ref(), dir).is_none()
}

/// Staged counts as tracked. A file outside of `dir` does not.
pub fn is_tracked(exec: &Context, dir: &Path, file: &Path) -> bool {
    let paths = relative_inside(dir, core::iter::once(file));

    !paths.is_empty()
        && exec
            .probe(
                "git",
                git_paths(dir, &["ls-files", "--error-unmatch"], &paths),
                GIT_TIMEOUT,
            )
            .is_ok_and(|listed| listed.success())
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

pub fn commit_staged(
    exec: &Context,
    dir: &Path,
    subject: &str,
    body: &str,
    paths: &[OsString],
) -> Result<String, GitError> {
    let configured = |key: &str| {
        exec.probe("git", git_in(dir, &["config", key]), GIT_TIMEOUT)
            .is_ok_and(|captured| captured.success() && !captured.stdout().trim().is_empty())
    };

    let identity = fallback_identity(
        configured("user.name"),
        configured("user.email"),
        drakeflake_flake::local_hostname(exec).as_deref(),
    );

    let mut args = git_in(dir, &["--literal-pathspecs"]);
    args.extend(identity.iter().map(arg));
    args.extend(["commit", "-m", subject, "-m", body, "--"].map(arg));
    args.extend(paths.iter().cloned());

    // Hooks may build the flake, and signing may ask for a passphrase.
    let stdout = run_git_within(exec, &args, LONG_TIMEOUT)?.into_stdout();

    Ok(stdout.lines().next().unwrap_or_default().trim().to_owned())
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
    let mut object = arg("HEAD:./");
    object.push(relative);

    let mut args = git_in(dir, &["show"]);
    args.push(object);

    match exec.probe("git", args, GIT_TIMEOUT) {
        Ok(shown) if shown.success() => Some(shown.into_stdout()),
        Ok(shown) => {
            log::debug!("no {} at HEAD: {}", file.display(), shown.stderr().trim());
            None
        }
        Err(error) => {
            log::warn!("cannot read {} at HEAD: {error}", file.display());
            None
        }
    }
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
