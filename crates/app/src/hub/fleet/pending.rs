//! What a deploy would bring to a node: the commits it is missing, and whether they change it.

use core::time::Duration;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use drakeflake_exec::{Captured, Context};
use drakeflake_flake::folder_ref;
use drakeflake_fleet::{Colmena, Effect, FleetError, NodeName, Reach, StorePath, Verdict};

const GIT_TIMEOUT: Duration = Duration::from_secs(20);
const COMMITS_SHOWN: usize = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    pub short: String,
    pub subject: String,
}

/// How the commit a node runs relates to the one checked out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pending {
    pub behind: usize,
    /// Commits the node runs that are not in the checked out history.
    pub ahead: usize,
    /// The newest commits the node is missing.
    pub commits: Vec<Commit>,
}

/// Nodes whose commit is unknown to this repository are left out.
pub fn pending(
    context: &Context,
    dir: &Path,
    reach: &BTreeMap<String, Reach>,
) -> BTreeMap<String, Pending> {
    let commits: BTreeMap<&str, &str> = reach
        .iter()
        .filter_map(|(name, reach)| match reach {
            Reach::Online(status) => Some((name.as_str(), status.commit()?)),
            Reach::Offline(_) | Reach::Failed(..) => None,
        })
        .collect();

    let known: BTreeMap<&str, Pending> = distinct(commits.values().copied())
        .into_iter()
        .filter_map(|commit| Some((commit, since(context, dir, commit)?)))
        .collect();

    commits
        .into_iter()
        .filter_map(|(name, commit)| Some((name.to_owned(), known.get(commit)?.clone())))
        .collect()
}

fn since(context: &Context, dir: &Path, commit: &str) -> Option<Pending> {
    let counts = git(
        context,
        dir,
        &[
            "rev-list",
            "--left-right",
            "--count",
            &format!("{commit}...HEAD"),
        ],
    )?;

    let (ahead, behind) = counts.trim().split_once('\t')?;
    let behind = behind.parse().ok()?;
    let ahead = ahead.parse().ok()?;

    let commits = if behind == 0 {
        Vec::new()
    } else {
        git(
            context,
            dir,
            &[
                "log",
                "--no-show-signature",
                "--format=%h %s",
                &format!("--max-count={COMMITS_SHOWN}"),
                &format!("{commit}..HEAD"),
            ],
        )?
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(short, subject)| Commit {
            short: short.to_owned(),
            subject: subject.to_owned(),
        })
        .collect()
    };

    Some(Pending {
        behind,
        ahead,
        commits,
    })
}

/// Evaluates the nodes at the commit each runs and as the flake is now, both without the recorded
/// commit. A node that does not evaluate at one of them gets no verdict.
pub fn verdicts(
    colmena: &Colmena,
    context: &Context,
    dir: &Path,
    running: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, Verdict>, FleetError> {
    let nodes: Vec<(NodeName, &str)> = running
        .iter()
        .filter_map(|(name, commit)| Some((name.parse().ok()?, commit.as_str())))
        .collect();

    if nodes.is_empty() {
        return Ok(BTreeMap::new());
    }

    let names: Vec<NodeName> = nodes.iter().map(|(name, _)| name.clone()).collect();
    let now = colmena.bare_systems(context, dir, None, &names)?;
    let mut found = BTreeMap::new();

    for commit in distinct(nodes.iter().map(|(_, commit)| *commit)) {
        let same_commit: Vec<NodeName> = nodes
            .iter()
            .filter(|(_, own)| *own == commit)
            .map(|(name, _)| name.clone())
            .collect();

        let Some(flake) = flake_at(context, dir, commit) else {
            continue;
        };

        let then = match colmena.bare_systems(context, dir, Some(&flake), &same_commit) {
            Ok(then) => then,
            Err(error) if error.is_cancelled() => return Err(error),
            Err(error) => {
                log::warn!("cannot evaluate the hive at {commit}: {error}");
                continue;
            }
        };

        found.extend(same_commit.iter().filter_map(|name| {
            let effect = effect(then.get(name.as_str())?, now.get(name.as_str())?);
            let commit = commit.to_owned();
            Some((name.as_str().to_owned(), Verdict { commit, effect }))
        }));
    }

    Ok(found)
}

fn effect(then: &StorePath, now: &StorePath) -> Effect {
    if then == now {
        Effect::Same
    } else {
        Effect::Differs
    }
}

/// Nix needs the whole hash.
fn flake_at(context: &Context, dir: &Path, commit: &str) -> Option<String> {
    let whole = git(
        context,
        dir,
        &["rev-parse", "--verify", &format!("{commit}^{{commit}}")],
    )?;

    let folder = folder_ref(dir);
    let joint = if folder.contains('?') { '&' } else { '?' };
    Some(format!("{folder}{joint}rev={}", whole.trim()))
}

fn distinct<'a>(commits: impl Iterator<Item = &'a str>) -> BTreeSet<&'a str> {
    commits.collect()
}

pub(super) fn git(context: &Context, dir: &Path, args: &[&str]) -> Option<String> {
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
