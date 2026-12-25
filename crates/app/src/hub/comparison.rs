//! What two states of the configuration set differently: two commits, or a commit and now.

use core::fmt;
use std::collections::BTreeSet;
use std::sync::Arc;

use drakeflake_evaluate::{Cache, EvalContext, Settings, SettingsError};
use drakeflake_exec::CancelToken;
use drakeflake_flake::{Nix, OptionSource, Target};
use drakeflake_git::{Commits, Repository, Revision};
use drakeflake_render::UserName;
use drakeflake_store::{Difference, differences};

use super::revisions::flake_at;
use super::{GenerationsMsg, Hub};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Side {
    /// The flake with its uncommitted changes.
    Now,
    Commit(String),
}

impl Side {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "now" => Some(Self::Now),
            _ => (!text.is_empty() && text.chars().all(|ch| ch.is_ascii_hexdigit()))
                .then(|| Self::Commit(text.to_owned())),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Now => "now",
            Self::Commit(hash) => hash,
        }
    }
}

#[derive(Debug)]
pub struct Comparison {
    pub from: Side,
    pub to: Side,
    pub found: Vec<Difference>,
    /// Users whose Home Manager settings do not evaluate on one of the sides.
    pub unread: BTreeSet<UserName>,
    /// How many options do not evaluate on one of the sides.
    pub skipped: usize,
}

#[derive(Debug)]
pub enum ComparisonError {
    NotLocal,
    UnknownCommit(String),
    Settings(SettingsError),
}

impl ComparisonError {
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::Settings(error) => error.is_cancelled(),
            Self::NotLocal | Self::UnknownCommit(_) => false,
        }
    }
}

impl fmt::Display for ComparisonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocal => f.write_str("Only a flake in a local folder has commits to compare."),
            Self::UnknownCommit(commit) => write!(f, "git does not know the commit {commit}."),
            Self::Settings(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for ComparisonError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NotLocal | Self::UnknownCommit(_) => None,
            Self::Settings(error) => Some(error),
        }
    }
}

impl From<SettingsError> for ComparisonError {
    fn from(error: SettingsError) -> Self {
        Self::Settings(error)
    }
}

pub fn load_revisions(hub: &Arc<Hub>) {
    hub.spawn_background("revisions", |hub, nix| {
        let target = hub.target();

        let found: Vec<Revision> = target
            .as_ref()
            .and_then(Target::local_dir)
            .and_then(|dir| Repository::at(nix.context(), &dir).commits(Commits::OfFolder))
            .unwrap_or_default();

        hub.mail
            .generations
            .post(GenerationsMsg::Revisions(target, found));
    });
}

pub fn start(hub: &Arc<Hub>, from: Side, to: Side) -> CancelToken {
    hub.spawn_cancellable("compare-commits", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("compare-commits", "Comparing the settings…");

        let result = hub
            .target()
            .ok_or(ComparisonError::NotLocal)
            .and_then(|target| compare(nix, &target, &hub.caches().for_target(&target), from, to))
            .inspect_err(|error| log::warn!("cannot compare the settings: {error}"));

        hub.mail.generations.post(GenerationsMsg::Compared(result));
    })
}

fn compare(
    nix: &Nix,
    target: &Target,
    cache: &Cache,
    from: Side,
    to: Side,
) -> Result<Comparison, ComparisonError> {
    let context = EvalContext { nix, target, cache };
    let before = settings(context, &from)?;
    let after = settings(context, &to)?;

    let mut found = differences(&before.snapshot()?, &after.snapshot()?);
    let unread: BTreeSet<UserName> = before.unread().union(after.unread()).cloned().collect();

    let prefixes: Vec<String> = unread
        .iter()
        .map(|user| OptionSource::HomeManager(user.clone()).prefix())
        .collect();

    found.retain(|difference| {
        let name = difference.name.as_str();

        !before.skipped().contains(name)
            && !after.skipped().contains(name)
            && !prefixes.iter().any(|prefix| name.starts_with(prefix))
    });

    Ok(Comparison {
        from,
        to,
        found,
        unread,
        skipped: before.skipped().union(after.skipped()).count(),
    })
}

fn settings(context: EvalContext<'_>, side: &Side) -> Result<Settings, ComparisonError> {
    let hash = match side {
        Side::Now => return Ok(Settings::now(context)?),
        Side::Commit(hash) => hash,
    };

    Settings::of_commit(context, hash, || {
        let dir = context
            .target
            .local_dir()
            .ok_or(ComparisonError::NotLocal)?;

        flake_at(context.nix.context(), &dir, hash)
            .ok_or_else(|| ComparisonError::UnknownCommit(hash.clone()))
    })
}

#[cfg(test)]
mod tests;
