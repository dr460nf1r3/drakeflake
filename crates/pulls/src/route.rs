use drakeflake_state::Commit;
use serde::{Deserialize, Serialize};

use crate::repo::Repo;

const MASTER: &str = "master";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Merged,
    /// The branch the channels are built from, after a merge into a staging branch.
    Main,
    Channel,
    Lock,
    Running,
}

/// Where an input gets its updates from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Follows {
    Branch(String),
    DefaultBranch,
    /// A fixed revision or a fixed release, which an update never moves.
    Pinned,
}

/// What a flake input and this machine use at the moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub follows: Follows,
    pub locked: Option<Commit>,
    /// The revision the running system was built from. Only known for nixpkgs.
    pub running: Option<Commit>,
}

/// What must contain the merge commit for a step to be reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// GitHub's own word on the pull request.
    Merge,
    Branch(String),
    Commit(Commit),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    Pinned,
    /// The change goes to another release than the input follows, so an update never brings it.
    OtherBranch {
        base: String,
        follows: String,
    },
}

/// The steps in the order a change passes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub steps: Vec<(Step, Target)>,
    pub note: Option<Note>,
}

impl Route {
    #[must_use = "only builds the route"]
    pub fn new(repo: &Repo, base: &str, default_branch: &str, facts: &Facts) -> Self {
        let mut steps = vec![(Step::Merged, Target::Merge)];
        let mut note = None;

        match followed_branch(facts, default_branch) {
            None => note = Some(Note::Pinned),
            Some(follows) if repo.is(&Repo::nixpkgs()) => {
                if release(base) == release(follows) {
                    steps.extend(nixpkgs_branches(base, follows));
                } else {
                    note = Some(other_branch(base, follows));
                }
            }
            Some(follows) if follows != base => note = Some(other_branch(base, follows)),
            Some(_) => {}
        }

        let locked = facts.locked.clone().map(|rev| (Step::Lock, rev));
        let running = facts.running.clone().map(|rev| (Step::Running, rev));

        steps.extend(
            locked
                .into_iter()
                .chain(running)
                .map(|(step, rev)| (step, Target::Commit(rev))),
        );

        Self { steps, note }
    }
}

fn followed_branch<'a>(facts: &'a Facts, default_branch: &'a str) -> Option<&'a str> {
    match &facts.follows {
        Follows::Branch(name) => Some(name),
        Follows::DefaultBranch => Some(default_branch),
        Follows::Pinned => None,
    }
}

fn other_branch(base: &str, follows: &str) -> Note {
    Note::OtherBranch {
        base: base.to_owned(),
        follows: follows.to_owned(),
    }
}

fn nixpkgs_branches(base: &str, follows: &str) -> Vec<(Step, Target)> {
    let main =
        release(base).map_or_else(|| MASTER.to_owned(), |number| format!("release-{number}"));

    let mut steps = Vec::new();

    if base != main && base != follows {
        steps.push((Step::Main, Target::Branch(main.clone())));
    }

    if follows != base && follows != main {
        steps.push((Step::Channel, Target::Branch(follows.to_owned())));
    }

    steps
}

/// The `26.11` in `nixos-26.11-small`. `None` for the unstable branches.
fn release(branch: &str) -> Option<&str> {
    branch.split('-').find(|part| {
        part.split_once('.')
            .is_some_and(|(year, month)| is_two_digits(year) && is_two_digits(month))
    })
}

fn is_two_digits(text: &str) -> bool {
    text.len() == 2 && text.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests;
