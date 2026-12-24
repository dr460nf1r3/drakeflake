//! How the checked out branch relates to the branch it follows on the git remote.

use core::fmt;
use std::ffi::OsStr;
use std::path::Path;
use std::time::SystemTime;

use drakeflake_exec::{Captured, Context, ExecError};
use log::Level;

use super::{GitState, git, outside_work_tree};

const DETACHED: &str = "(detached)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checkout {
    pub head: Head,
    /// Files with uncommitted changes in the whole repository.
    pub changed: usize,
    pub fetched: Option<SystemTime>,
    /// Where the asked folder is inside of the repository. Empty at its top.
    pub folder: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Head {
    Detached,
    Branch {
        name: String,
        upstream: Option<Upstream>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Upstream {
    pub name: String,
    /// `None` before the first fetch of the upstream branch.
    pub distance: Option<Distance>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Distance {
    pub ahead: usize,
    pub behind: usize,
}

#[derive(Debug)]
pub enum CheckoutError {
    NoRepository,
    /// Git distrusts a repository of another user.
    Refused,
    Run(ExecError),
    Git(String),
}

impl fmt::Display for CheckoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRepository => f.write_str("The folder is in no git repository."),
            Self::Refused => f.write_str(
                "Git does not read this repository, because its files belong to another user.",
            ),
            Self::Run(error) => error.fmt(f),
            Self::Git(message) => write!(f, "Git could not read the repository: {message}"),
        }
    }
}

impl core::error::Error for CheckoutError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Run(error) => Some(error),
            Self::NoRepository | Self::Refused | Self::Git(_) => None,
        }
    }
}

impl Checkout {
    pub fn read(exec: &Context, dir: &Path) -> Result<Self, CheckoutError> {
        let place = run(
            exec,
            dir,
            &[
                "rev-parse",
                "--is-inside-work-tree",
                "--show-prefix",
                "--git-path",
                "FETCH_HEAD",
            ],
        )?;

        if !place.success() {
            return Err(match outside_work_tree(Ok(&place), dir) {
                Some(GitState::NotARepository) => CheckoutError::NoRepository,
                Some(GitState::Refused) => CheckoutError::Refused,
                Some(GitState::Tracked | GitState::Untracked | GitState::Unknown) | None => {
                    failure(&place)
                }
            });
        }

        let mut lines = place.stdout().lines();

        if lines.next() != Some("true") {
            return Err(CheckoutError::NoRepository);
        }

        let folder = lines.next().unwrap_or_default().trim_end_matches('/');
        let fetched = lines.next().and_then(|file| last_fetch(&dir.join(file)));

        let status = run(
            exec,
            dir,
            &[
                "--no-optional-locks",
                "status",
                "--porcelain=v2",
                "--branch",
                "--ahead-behind",
                "--untracked-files=normal",
            ],
        )?;

        if !status.success() {
            return Err(failure(&status));
        }

        let (head, changed) = parse_status(status.stdout());

        Ok(Self {
            head,
            changed,
            fetched,
            folder: folder.to_owned(),
        })
    }
}

/// The remote the upstream of `branch` is on.
#[must_use = "only reads the settings of the repository"]
pub fn remote_of(exec: &Context, dir: &Path, branch: &str) -> Option<String> {
    let key = format!("branch.{branch}.remote");
    let found = run(exec, dir, &["config", "--get", &key]).ok()?;
    let remote = found.stdout().trim();

    (found.success() && !remote.is_empty()).then(|| remote.to_owned())
}

fn run(exec: &Context, dir: &Path, args: &[&str]) -> Result<Captured, CheckoutError> {
    let args = [OsStr::new("-C"), dir.as_os_str()]
        .into_iter()
        .chain(args.iter().map(OsStr::new));

    exec.run(git(args).failure(Level::Debug))
        .map_err(CheckoutError::Run)
}

fn failure(captured: &Captured) -> CheckoutError {
    CheckoutError::Git(captured.stderr().trim().to_owned())
}

/// Git empties the file when a fetch fails.
fn last_fetch(file: &Path) -> Option<SystemTime> {
    let found = file.metadata().ok()?;

    if found.len() == 0 {
        return None;
    }

    found.modified().ok()
}

fn parse_status(text: &str) -> (Head, usize) {
    let mut branch = None;
    let mut upstream = None;
    let mut distance = None;
    let mut changed = 0;

    for line in text.lines() {
        match line.strip_prefix("# ").map(|header| header.split_once(' ')) {
            None => changed += 1,
            Some(Some(("branch.head", name))) => {
                branch = Some(name).filter(|name| *name != DETACHED);
            }
            Some(Some(("branch.upstream", name))) => upstream = Some(name),
            Some(Some(("branch.ab", counts))) => distance = parse_distance(counts),
            Some(_) => {}
        }
    }

    let head = branch.map_or(Head::Detached, |name| Head::Branch {
        name: name.to_owned(),
        upstream: upstream.map(|followed| Upstream {
            name: followed.to_owned(),
            distance,
        }),
    });

    (head, changed)
}

fn parse_distance(counts: &str) -> Option<Distance> {
    let (ahead, behind) = counts.split_once(' ')?;

    Some(Distance {
        ahead: ahead.strip_prefix('+')?.parse().ok()?,
        behind: behind.strip_prefix('-')?.parse().ok()?,
    })
}

#[cfg(test)]
mod tests;
