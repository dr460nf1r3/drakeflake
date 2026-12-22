//! A plain update hits GitHub's API rate limit, where Nix keeps the old revision and still succeeds.

use super::release::next_release;
use super::{LockedInput, Pin, UpdateCheck, is_full_rev, is_input_name};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inputs<'a> {
    All,
    Named(&'a [String]),
}

/// What an input must be locked to after the update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expect {
    Rev(String),
    /// A tarball's "revision" is a release name, not a hex commit, so its URL is checked.
    Url(String),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct UpdatePlan {
    overrides: Vec<(String, String)>,
    update: Vec<String>,
    expected: Vec<(String, Expect)>,
}

impl UpdatePlan {
    #[must_use = "the plan is only built, nothing is updated"]
    pub fn new(checked: &[(&LockedInput, UpdateCheck)], inputs: Inputs<'_>) -> Self {
        let mut plan = Self::default();

        // A name that is not a plain identifier would reach nix as an option.
        let wanted = |input: &LockedInput| {
            is_input_name(&input.name)
                && match inputs {
                    Inputs::All => true,
                    Inputs::Named(names) => names.contains(&input.name),
                }
        };

        for (input, check) in checked.iter().filter(|(input, _)| wanted(input)) {
            match check {
                UpdateCheck::Available {
                    rev,
                    lock_url: Some(url),
                    compare_url: _,
                } => {
                    plan.overrides.push((input.name.clone(), url.clone()));

                    let expect = if is_full_rev(rev) {
                        Expect::Rev(rev.clone())
                    } else {
                        Expect::Url(url.clone())
                    };

                    plan.expected.push((input.name.clone(), expect));
                }
                UpdateCheck::Available {
                    rev: _,
                    compare_url: _,
                    lock_url: _,
                }
                | UpdateCheck::Failed { error: _ } => {
                    plan.update.push(input.name.clone());
                }
                UpdateCheck::NotCheckable { reason: _ }
                    if input.kind.follows().is_none() && input.pin == Pin::Floating =>
                {
                    plan.update.push(input.name.clone());
                }
                UpdateCheck::UpToDate
                | UpdateCheck::NotCheckable { reason: _ }
                | UpdateCheck::Cancelled => {}
            }
        }

        plan
    }

    /// Moves every input that follows a release to the one after it.
    #[must_use = "the plan is only built, nothing is updated"]
    pub fn next_release(inputs: &[LockedInput]) -> Self {
        Self {
            overrides: inputs
                .iter()
                .filter(|input| is_input_name(&input.name))
                .filter_map(|input| Some((input.name.clone(), next_release(input)?.1)))
                .collect(),
            ..Self::default()
        }
    }

    #[must_use = "only checks the plan"]
    pub const fn is_empty(&self) -> bool {
        self.overrides.is_empty() && self.update.is_empty()
    }

    /// `flake lock` when only overrides remain, since an update without names updates every input.
    #[must_use = "the arguments are only built, nothing runs"]
    pub fn args(&self) -> impl Iterator<Item = &str> {
        let command = if self.update.is_empty() {
            "lock"
        } else {
            "update"
        };

        ["flake", command]
            .into_iter()
            .chain(self.update.iter().map(String::as_str))
            .chain(
                self.overrides
                    .iter()
                    .flat_map(|(name, url)| ["--override-input", name, url]),
            )
    }

    #[must_use = "the inputs are only listed, nothing is reported"]
    pub fn not_updated(&self, after: &[LockedInput]) -> Vec<String> {
        self.expected
            .iter()
            .filter(|(name, expect)| {
                !after.iter().any(|input| {
                    input.name == *name
                        && match expect {
                            Expect::Rev(rev) => input.rev.as_ref() == Some(rev),
                            Expect::Url(url) => input.locked_url.as_ref() == Some(url),
                        }
                })
            })
            .map(|(name, _)| name.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests;
