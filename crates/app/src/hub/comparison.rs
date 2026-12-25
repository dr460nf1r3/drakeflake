//! What two states of the configuration set differently: two commits, or a commit and now.

use core::fmt;
use core::str::FromStr as _;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use drakeflake_evaluate::cache::{HOME_USERS_FILE, VALUES_FILE, VALUES_SKIP_FILE};
use drakeflake_evaluate::{Cache, EvalContext, Skipped, evaluate_values};
use drakeflake_exec::CancelToken;
use drakeflake_flake::{EVAL_VERSION, FlakeError, Nix, OptionSource, Target};
use drakeflake_render::UserName;
use drakeflake_store::{Difference, ParseError, ValueSnapshot, differences};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::home::HomeFiles;
use super::revisions::{Revision, flake_at, revisions};
use super::{GenerationsMsg, Hub};

const COMMIT_PREFIX: &str = "commit-";
const COMMITS_CACHED: usize = 6;
/// The system repeats every Home Manager setting in it.
const HOME_USERS_OPTION: &str = "home-manager.users";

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
    Evaluate(FlakeError),
    Read(serde_json::Error),
    Parse(ParseError),
}

impl ComparisonError {
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::Evaluate(error) => error.is_cancelled(),
            Self::NotLocal | Self::UnknownCommit(_) | Self::Read(_) | Self::Parse(_) => false,
        }
    }
}

impl fmt::Display for ComparisonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocal => f.write_str("Only a flake in a local folder has commits to compare."),
            Self::UnknownCommit(commit) => write!(f, "git does not know the commit {commit}."),
            Self::Evaluate(error) => error.fmt(f),
            Self::Read(error) => error.fmt(f),
            Self::Parse(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for ComparisonError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NotLocal | Self::UnknownCommit(_) => None,
            Self::Evaluate(error) => Some(error),
            Self::Read(error) => Some(error),
            Self::Parse(error) => Some(error),
        }
    }
}

/// What the user sets, for the system and every Home Manager user.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Settings {
    values: Map<String, Value>,
    /// Options that failed to evaluate, so nothing is known about them.
    skipped: BTreeSet<String>,
    #[serde(skip)]
    unread: BTreeSet<UserName>,
}

impl Settings {
    fn add(&mut self, tree: &OptionSource, (text, skipped): Answer) -> Result<(), ComparisonError> {
        let values: Map<String, Value> =
            serde_json::from_str(&text).map_err(ComparisonError::Read)?;

        let prefix = tree.prefix();
        self.values.extend(values);
        self.skipped.extend(
            skipped
                .iter()
                .map(|skipped| format!("{prefix}{}", skipped.name())),
        );
        Ok(())
    }

    fn snapshot(&self) -> Result<ValueSnapshot, ComparisonError> {
        let text = serde_json::to_string(&self.values).map_err(ComparisonError::Read)?;
        ValueSnapshot::from_str(&text).map_err(ComparisonError::Parse)
    }
}

type Answer = (String, Vec<Skipped>);

pub fn load_revisions(hub: &Arc<Hub>) {
    hub.spawn_background("revisions", |hub, nix| {
        let target = hub.target();

        let found: Vec<Revision> = target
            .as_ref()
            .and_then(Target::local_dir)
            .and_then(|dir| revisions(nix.context(), &dir))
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
    let before = settings(nix, target, cache, &from)?;
    let after = settings(nix, target, cache, &to)?;

    let mut found = differences(&before.snapshot()?, &after.snapshot()?);
    let unread: BTreeSet<UserName> = before.unread.union(&after.unread).cloned().collect();

    let prefixes: Vec<String> = unread
        .iter()
        .map(|user| OptionSource::HomeManager(user.clone()).prefix())
        .collect();

    found.retain(|difference| {
        let name = difference.name.as_str();

        !before.skipped.contains(name)
            && !after.skipped.contains(name)
            && !prefixes.iter().any(|prefix| name.starts_with(prefix))
    });

    Ok(Comparison {
        from,
        to,
        found,
        unread,
        skipped: before.skipped.union(&after.skipped).count(),
    })
}

fn settings(
    nix: &Nix,
    target: &Target,
    cache: &Cache,
    side: &Side,
) -> Result<Settings, ComparisonError> {
    match side {
        Side::Now => {
            let fingerprint = drakeflake_flake::fingerprint(nix, target)
                .inspect_err(|error| log::warn!("evaluating the settings again: {error}"))
                .ok();

            let current = cache.is_current(fingerprint.as_deref()).then_some(cache);
            evaluate(nix, target, current)
        }
        Side::Commit(hash) => {
            let file = format!("{COMMIT_PREFIX}{hash}-v{EVAL_VERSION}.json");

            if let Some(known) = cache.read_parsed(&file, |text| serde_json::from_str(text)) {
                return Ok(known);
            }

            let dir = target.local_dir().ok_or(ComparisonError::NotLocal)?;
            let flake = flake_at(nix.context(), &dir, hash)
                .ok_or_else(|| ComparisonError::UnknownCommit(hash.clone()))?;

            let then = Target {
                flake,
                ..target.clone()
            };

            let found = evaluate(nix, &then, None)?;

            if found.unread.is_empty() {
                keep(cache, &file, &found);
            }

            Ok(found)
        }
    }
}

fn evaluate(
    nix: &Nix,
    target: &Target,
    cached: Option<&Cache>,
) -> Result<Settings, ComparisonError> {
    let mut all = Settings::default();
    let system = OptionSource::from(target.kind);

    let own = values(nix, target, cached, &system).map_err(ComparisonError::Evaluate)?;
    all.add(&system, own)?;
    all.values.remove(HOME_USERS_OPTION);

    for user in home_users(nix, target, cached).map_err(ComparisonError::Evaluate)? {
        let tree = OptionSource::HomeManager(user.clone());

        match values(nix, target, cached, &tree) {
            Ok(answer) => all.add(&tree, answer)?,
            Err(error) if error.is_cancelled() => return Err(ComparisonError::Evaluate(error)),
            Err(error) => {
                log::warn!("cannot read the settings of {user}: {error}");
                all.unread.insert(user);
            }
        }
    }

    Ok(all)
}

fn home_users(
    nix: &Nix,
    target: &Target,
    cached: Option<&Cache>,
) -> Result<Vec<UserName>, FlakeError> {
    let known = cached
        .and_then(|cache| cache.read_parsed(HOME_USERS_FILE, |text| serde_json::from_str(text)));

    known.map_or_else(
        || Ok(drakeflake_flake::home_manager_users(nix, target)?.unwrap_or_default()),
        Ok,
    )
}

fn values(
    nix: &Nix,
    target: &Target,
    cached: Option<&Cache>,
    tree: &OptionSource,
) -> Result<Answer, FlakeError> {
    let (file, skip_file) = match tree {
        OptionSource::System | OptionSource::Home => {
            (VALUES_FILE.to_owned(), VALUES_SKIP_FILE.to_owned())
        }
        OptionSource::HomeManager(user) => {
            let files = HomeFiles::of(user);
            (files.values, files.values_skip)
        }
    };

    if let Some(cache) = cached
        && let Some(text) = cache.read(&file)
    {
        let skipped = cache.read_list(&skip_file);
        let skipped = skipped.iter().map(|entry| Skipped::from(entry.as_str()));
        return Ok((text, skipped.collect()));
    }

    // The skip list of the app belongs to the flake as it is now.
    let context = EvalContext {
        nix,
        target,
        cache: &Cache::for_target_in(None, target),
    };

    let (text, skipped) = evaluate_values(context, tree, &skip_file, &|_, _| {});
    Ok((text?, skipped))
}

fn keep(cache: &Cache, file: &str, settings: &Settings) {
    let written = serde_json::to_string(settings)
        .map_err(std::io::Error::other)
        .and_then(|text| cache.write(file, &text));

    match (written, cache.dir()) {
        (Ok(()), Some(dir)) => {
            for old in kept_commits(dir).into_iter().skip(COMMITS_CACHED) {
                cache.remove(&old).ok();
            }
        }
        (Ok(()), None) => {}
        (Err(error), _) => log::warn!("the settings of a commit are not cached: {error}"),
    }
}

/// The newest first.
fn kept_commits(dir: &Path) -> Vec<String> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|file| {
            let name = file.file_name().into_string().ok()?;
            let written = file.metadata().ok()?.modified().ok()?;
            name.starts_with(COMMIT_PREFIX).then_some((written, name))
        })
        .collect();

    files.sort_unstable_by(|first, second| second.cmp(first));
    files.into_iter().map(|(_, name)| name).collect()
}

#[cfg(test)]
mod tests;
