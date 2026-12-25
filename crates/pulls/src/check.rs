use std::collections::{BTreeMap, BTreeSet};

use drakeflake_state::Commit;

use crate::error::GithubError;
use crate::github::Github;
use crate::repo::Repo;
use crate::route::{Facts, Step, Target};
use crate::sources::Sources;
use crate::tracked::{Answer, PullState, Tracked};

/// The newest commit of each branch, by repository in lower case.
type Tips = BTreeMap<String, BTreeMap<String, Commit>>;

/// Whether a pull request closed without a merge is asked about again. It can be reopened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closed {
    Ask,
    Skip,
}

/// What went wrong. The entries keep what they knew before.
#[derive(Debug, Default)]
pub struct Checked {
    pub failed: Vec<(Repo, u32, GithubError)>,
    /// Ended the round, so the entries after it were not checked.
    pub stopped: Option<GithubError>,
    /// Why the requests went out without the token of the GitHub CLI.
    pub login_problem: Option<String>,
}

impl Checked {
    /// The error that kept GitHub from telling anything about `pull`.
    pub(crate) fn take_error_without_answer(&mut self, pull: &Tracked) -> Option<GithubError> {
        if !pull.base.is_empty() {
            return None;
        }

        self.failed
            .pop()
            .map(|(_, _, error)| error)
            .or_else(|| self.stopped.take())
    }
}

/// One check of several entries.
struct Round<'a> {
    github: Github<'a>,
    /// An entry whose input is gone is skipped.
    sources: &'a Sources,
    closed: Closed,
    now: i64,
    failed: Vec<(Repo, u32, GithubError)>,
}

impl Round<'_> {
    fn run(&mut self, pulls: &mut [Tracked]) -> Result<(), GithubError> {
        self.refresh_states(pulls)?;
        let tips = self.read_tips(pulls)?;
        self.follow_all(pulls, &tips)
    }

    /// A merge never goes away, so a merged one is not asked about.
    fn refresh_states(&mut self, pulls: &mut [Tracked]) -> Result<(), GithubError> {
        let unsettled = pulls.iter_mut().filter(|pull| {
            let asked = match pull.state {
                PullState::Open => true,
                PullState::Closed => self.closed == Closed::Ask,
                PullState::Merged(_) => false,
            };

            asked && self.sources.facts(pull).is_some()
        });

        for pull in unsettled {
            match self.github.pull(&pull.repo, pull.number) {
                Ok(answer) => {
                    pull.update(answer);

                    if pull.merge_commit().is_none() {
                        pull.checked_at = self.now;
                    }
                }
                Err(error) => note_failure(&mut self.failed, pull, error)?,
            }
        }

        Ok(())
    }

    /// One `git ls-remote` per repository, for the branches some merged entry still waits for.
    fn read_tips(&self, pulls: &[Tracked]) -> Result<Tips, GithubError> {
        let mut wanted: BTreeMap<String, (&Repo, BTreeSet<String>)> = BTreeMap::new();

        let merged = pulls
            .iter()
            .filter(|pull| pull.merge_commit().is_some())
            .filter_map(|pull| Some((pull, pull.route(self.sources.facts(pull)?))));

        for (pull, route) in merged {
            for (step, target) in route.steps {
                if let Target::Branch(name) = &target
                    && !pull.has_reached(step, &target)
                {
                    wanted
                        .entry(repo_key(&pull.repo))
                        .or_insert_with(|| (&pull.repo, BTreeSet::new()))
                        .1
                        .insert(name.clone());
                }
            }
        }

        wanted
            .into_iter()
            .map(|(key, (repo, branches))| Ok((key, self.github.tips(repo, &branches)?)))
            .collect()
    }

    fn follow_all(&mut self, pulls: &mut [Tracked], tips: &Tips) -> Result<(), GithubError> {
        let none = BTreeMap::new();

        for pull in pulls {
            let Some(facts) = self.sources.facts(pull) else {
                continue;
            };

            let tips = tips.get(&repo_key(&pull.repo)).unwrap_or(&none);

            let Some(commit) = pull.merge_commit().cloned() else {
                continue;
            };

            match self.follow(pull, &commit, facts, tips) {
                Ok(()) => pull.checked_at = self.now,
                Err(error) => note_failure(&mut self.failed, pull, error)?,
            }
        }

        Ok(())
    }

    /// Goes on from the first missing step, and stops at the first one that is not reached.
    fn follow(
        &self,
        pull: &mut Tracked,
        commit: &Commit,
        facts: &Facts,
        tips: &BTreeMap<String, Commit>,
    ) -> Result<(), GithubError> {
        for (step, target) in pull.route(facts).steps {
            if pull.has_reached(step, &target) {
                continue;
            }

            let (branch, revision) = match target {
                Target::Merge => return Ok(()),
                Target::Branch(name) => match tips.get(&name).cloned() {
                    Some(tip) => (Some(name), tip),
                    None => return Ok(()),
                },
                Target::Commit(revision) => (None, revision),
            };

            let contained = match pull.known(&revision) {
                Some(contained) => contained,
                None => self.github.contains(&pull.repo, &revision, commit)?,
            };

            let answer = Answer {
                branch,
                revision,
                contained,
                at: self.now,
            };

            record(pull, step, answer);

            if !contained {
                return Ok(());
            }
        }

        Ok(())
    }
}

/// The same answer again keeps the time of the first one.
fn record(pull: &mut Tracked, step: Step, answer: Answer) {
    let unchanged = pull
        .answers
        .get(&step)
        .is_some_and(|known| known.revision == answer.revision && known.branch == answer.branch);

    if !unchanged {
        pull.answers.insert(step, answer);
    }
}

/// Brings every entry up to date with as few requests as possible.
pub fn check_all(
    github: Github<'_>,
    pulls: &mut [Tracked],
    sources: &Sources,
    closed: Closed,
    now: i64,
) -> Checked {
    let mut round = Round {
        github,
        sources,
        closed,
        now,
        failed: Vec::new(),
    };

    let stopped = round.run(pulls).err();

    Checked {
        failed: round.failed,
        stopped,
        login_problem: github.login_problem(),
    }
}

/// Keeps a failure of one entry, or hands back one that ends the round.
fn note_failure(
    failed: &mut Vec<(Repo, u32, GithubError)>,
    pull: &Tracked,
    error: GithubError,
) -> Result<(), GithubError> {
    if error.ends_round() {
        return Err(error);
    }

    failed.push((pull.repo.clone(), pull.number, error));
    Ok(())
}

fn repo_key(repo: &Repo) -> String {
    repo.to_string().to_ascii_lowercase()
}

#[cfg(test)]
mod tests;
