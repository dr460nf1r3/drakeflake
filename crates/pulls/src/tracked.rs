use std::collections::BTreeMap;

use drakeflake_state::Commit;
use serde::{Deserialize, Serialize};

use crate::github::Pull;
use crate::repo::Repo;
use crate::route::{Facts, Follows, Route, Step, Target};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PullState {
    #[default]
    Open,
    /// Closed without a merge.
    Closed,
    Merged(Commit),
}

impl PullState {
    #[must_use = "only names the state"]
    pub const fn key(&self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
            Self::Merged(_) => "merged",
        }
    }
}

/// Whether `revision` had the merge commit, and since when that is known.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// The branch `revision` was the tip of. The input can follow another one since then.
    #[serde(default)]
    pub branch: Option<String>,
    pub revision: Commit,
    pub contained: bool,
    /// Seconds since the epoch.
    pub at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tracked {
    /// The name of the flake input.
    pub input: String,
    pub repo: Repo,
    pub number: u32,
    pub title: String,
    pub base: String,
    pub default_branch: String,
    pub state: PullState,
    #[serde(default)]
    pub answers: BTreeMap<Step, Answer>,
    pub checked_at: i64,
    /// The tray told the user that an update brings it.
    #[serde(default)]
    pub announced: bool,
}

/// A change that only waits for an update of the input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrival {
    /// The name and number, as `nixpkgs #605218`.
    pub pull: String,
    pub input: String,
    /// The branch an update of the input follows.
    pub branch: String,
}

impl Tracked {
    /// Knows nothing about the pull request until the first check.
    #[must_use = "only builds the entry"]
    pub const fn new(input: String, repo: Repo, number: u32) -> Self {
        Self {
            input,
            repo,
            number,
            title: String::new(),
            base: String::new(),
            default_branch: String::new(),
            state: PullState::Open,
            answers: BTreeMap::new(),
            checked_at: 0,
            announced: false,
        }
    }

    pub(crate) fn update(&mut self, pull: Pull) {
        self.title = pull.title;
        self.base = pull.base;
        self.default_branch = pull.default_branch;
        self.state = pull.state;
    }

    #[must_use = "only compares the entries"]
    pub fn is(&self, repo: &Repo, number: u32) -> bool {
        self.number == number && self.repo.is(repo)
    }

    #[must_use = "only builds the route"]
    pub fn route(&self, facts: &Facts) -> Route {
        Route::new(&self.repo, &self.base, &self.default_branch, facts)
    }

    #[must_use = "only reads the merge commit"]
    pub const fn merge_commit(&self) -> Option<&Commit> {
        match &self.state {
            PullState::Merged(commit) => Some(commit),
            PullState::Open | PullState::Closed => None,
        }
    }

    /// A branch that had the commit once keeps it. A lock or a system can go back.
    #[must_use = "only reads the answers"]
    pub fn has_reached(&self, step: Step, target: &Target) -> bool {
        let answer = || self.answers.get(&step).filter(|answer| answer.contained);

        match target {
            Target::Merge => self.merge_commit().is_some(),
            Target::Branch(name) => {
                answer().is_some_and(|it| it.branch.as_deref() == Some(name.as_str()))
            }
            Target::Commit(revision) => answer().is_some_and(|it| it.revision == *revision),
        }
    }

    /// Whether `revision` holds the merge commit, which never changes for a fixed revision.
    pub(crate) fn known(&self, revision: &Commit) -> Option<bool> {
        self.answers
            .values()
            .find(|answer| answer.revision == *revision)
            .map(|answer| answer.contained)
    }

    #[must_use = "only reads the answers"]
    pub fn is_done(&self, facts: &Facts) -> bool {
        self.route(facts)
            .steps
            .iter()
            .all(|(step, target)| self.has_reached(*step, target))
    }

    /// Nothing but an update of the input is missing.
    #[must_use = "only reads the answers"]
    pub fn waits_for_update(&self, facts: &Facts) -> bool {
        self.route(facts).note.is_none()
            && !self.is_unchecked(facts)
            && matches!(self.next_step(facts), Some((Step::Lock, _)))
    }

    #[must_use = "only reads the answers"]
    pub fn arrival(&self, facts: &Facts) -> Option<Arrival> {
        self.waits_for_update(facts).then(|| Arrival {
            pull: format!("{} #{}", self.repo.name(), self.number),
            input: self.input.clone(),
            branch: match &facts.follows {
                Follows::Branch(name) => name.clone(),
                Follows::DefaultBranch | Follows::Pinned => self.base.clone(),
            },
        })
    }

    /// The lock or the running system changed since the last check, so nobody knows whether the
    /// new revision has the commit.
    #[must_use = "only reads the answers"]
    pub fn is_unchecked(&self, facts: &Facts) -> bool {
        match self.next_step(facts) {
            Some((step, Target::Commit(revision))) => self
                .answers
                .get(&step)
                .is_none_or(|answer| answer.revision != revision),
            Some((_, Target::Merge | Target::Branch(_))) | None => false,
        }
    }

    fn next_step(&self, facts: &Facts) -> Option<(Step, Target)> {
        self.route(facts)
            .steps
            .into_iter()
            .find(|(step, target)| !self.has_reached(*step, target))
    }
}

#[cfg(test)]
mod tests;
