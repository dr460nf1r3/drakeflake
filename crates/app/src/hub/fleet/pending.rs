//! What a deploy would bring to a node: the commits it is missing, and whether they change it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use drakeflake_exec::Context;
use drakeflake_fleet::{Colmena, Effect, FleetError, NodeName, Reach, StorePath, Verdict};
use drakeflake_git::{Commits, Distance, Repository, Revision};

use crate::hub::revisions::flake_at;

/// How the commit a node runs relates to the one checked out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pending {
    pub behind: usize,
    /// Commits the node runs that are not in the checked out history.
    pub ahead: usize,
    /// The newest commits the node is missing.
    pub commits: Vec<Revision>,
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
    let repository = Repository::at(context, dir);
    let Distance { ahead, behind } = repository.distance_of(commit)?;

    let commits = if behind == 0 {
        Vec::new()
    } else {
        repository.commits(Commits::Since(commit))?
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

fn distinct<'a>(commits: impl Iterator<Item = &'a str>) -> BTreeSet<&'a str> {
    commits.collect()
}

#[cfg(test)]
mod tests;
