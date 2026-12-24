//! The commits of a flake, and the flake as it was at one of them.

use core::time::Duration;
use std::path::Path;

use drakeflake_exec::{Captured, Context};
use drakeflake_flake::folder_ref;

const GIT_TIMEOUT: Duration = Duration::from_secs(20);
const COMMITS_LISTED: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    pub hash: String,
    /// Seconds since the epoch.
    pub date: u64,
    pub subject: String,
}

/// The newest commits that touched `dir`, or `None` outside of a git repository.
pub fn revisions(context: &Context, dir: &Path) -> Option<Vec<Revision>> {
    let log = git(
        context,
        dir,
        &[
            "log",
            "--no-show-signature",
            "--format=%H%x09%ct%x09%s",
            &format!("--max-count={COMMITS_LISTED}"),
            "--",
            ".",
        ],
    )?;

    Some(log.lines().filter_map(revision).collect())
}

fn revision(line: &str) -> Option<Revision> {
    let (hash, rest) = line.split_once('\t')?;
    let (date, subject) = rest.split_once('\t')?;

    Some(Revision {
        hash: hash.to_owned(),
        date: date.parse().ok()?,
        subject: subject.to_owned(),
    })
}

/// Nix needs the whole hash.
pub fn flake_at(context: &Context, dir: &Path, commit: &str) -> Option<String> {
    let whole = git(
        context,
        dir,
        &["rev-parse", "--verify", &format!("{commit}^{{commit}}")],
    )?;

    let folder = folder_ref(dir);
    let joint = if folder.contains('?') { '&' } else { '?' };
    Some(format!("{folder}{joint}rev={}", whole.trim()))
}

pub fn git(context: &Context, dir: &Path, args: &[&str]) -> Option<String> {
    let mut full = vec!["-C", dir.to_str()?];
    full.extend_from_slice(args);

    context
        .probe("git", full, GIT_TIMEOUT)
        .ok()
        .filter(Captured::success)
        .map(Captured::into_stdout)
}

#[cfg(test)]
mod tests;
