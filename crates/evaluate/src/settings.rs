//! Everything the user sets, for the system and every Home Manager user.

use core::fmt;
use core::str::FromStr as _;
use std::collections::BTreeSet;

use drakeflake_flake::{EVAL_VERSION, FlakeError, OptionSource, Target};
use drakeflake_render::UserName;
use drakeflake_store::{ParseError, ValueSnapshot};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::cache::{Cache, CacheUse, VALUES_FILE, VALUES_SKIP_FILE, tree_file};
use crate::evaluate::{EvalContext, values_text};
use crate::skipped::Skipped;

const COMMIT_PREFIX: &str = "commit-";
const COMMITS_CACHED: usize = 6;
/// The system repeats every Home Manager setting in it.
const HOME_USERS_OPTION: &str = "home-manager.users";

#[derive(Debug)]
pub enum SettingsError {
    Evaluate(FlakeError),
    Read(serde_json::Error),
    Parse(ParseError),
}

impl SettingsError {
    #[must_use = "only inspects the error"]
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::Evaluate(error) => error.is_cancelled(),
            Self::Read(_) | Self::Parse(_) => false,
        }
    }
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Evaluate(error) => error.fmt(f),
            Self::Read(error) => error.fmt(f),
            Self::Parse(error) => error.fmt(f),
        }
    }
}

impl core::error::Error for SettingsError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Evaluate(error) => Some(error),
            Self::Read(error) => Some(error),
            Self::Parse(error) => Some(error),
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Settings {
    values: Map<String, Value>,
    /// Options that failed to evaluate, so nothing is known about them.
    skipped: BTreeSet<String>,
    /// Users whose Home Manager settings do not evaluate.
    #[serde(skip)]
    unread: BTreeSet<UserName>,
}

type Answer = (String, Vec<Skipped>);

impl Settings {
    /// Those of the flake as it is, from the cache when it is current.
    pub fn now(context: EvalContext<'_>) -> Result<Self, SettingsError> {
        let EvalContext { nix, target, cache } = context;
        let fingerprint = drakeflake_flake::fingerprint(nix, target)
            .inspect_err(|error| log::warn!("evaluating the settings again: {error}"))
            .ok();

        evaluate(
            context,
            if cache.is_current(fingerprint.as_deref()) {
                CacheUse::Reuse
            } else {
                CacheUse::Rebuild
            },
        )
    }

    /// Those of a commit, which never change. `flake` names the commit for Nix.
    pub fn of_commit<E>(
        context: EvalContext<'_>,
        commit: &str,
        flake: impl FnOnce() -> Result<String, E>,
    ) -> Result<Self, E>
    where
        E: From<SettingsError>,
    {
        let file = format!("{COMMIT_PREFIX}{commit}-v{EVAL_VERSION}.json");
        let cache = context.cache;

        if let Some(known) = cache.read_parsed(&file, |text| serde_json::from_str(text)) {
            return Ok(known);
        }

        let then = Target {
            flake: flake()?,
            ..context.target.clone()
        };

        let found = evaluate(
            EvalContext {
                target: &then,
                ..context
            },
            CacheUse::Rebuild,
        )?;

        if found.unread.is_empty() {
            keep(cache, &file, &found);
        }

        Ok(found)
    }

    #[must_use = "only borrows the names"]
    pub const fn skipped(&self) -> &BTreeSet<String> {
        &self.skipped
    }

    #[must_use = "only borrows the users"]
    pub const fn unread(&self) -> &BTreeSet<UserName> {
        &self.unread
    }

    pub fn snapshot(&self) -> Result<ValueSnapshot, SettingsError> {
        let text = serde_json::to_string(&self.values).map_err(SettingsError::Read)?;
        ValueSnapshot::from_str(&text).map_err(SettingsError::Parse)
    }

    fn add(&mut self, tree: &OptionSource, (text, skipped): Answer) -> Result<(), SettingsError> {
        let values: Map<String, Value> =
            serde_json::from_str(&text).map_err(SettingsError::Read)?;

        let prefix = tree.prefix();
        self.values.extend(values);
        self.skipped.extend(
            skipped
                .iter()
                .map(|skipped| format!("{prefix}{}", skipped.name())),
        );
        Ok(())
    }
}

fn evaluate(context: EvalContext<'_>, cache_use: CacheUse) -> Result<Settings, SettingsError> {
    let mut all = Settings::default();
    let system = OptionSource::from(context.target.kind);

    let own = values(context, cache_use, &system).map_err(SettingsError::Evaluate)?;
    all.add(&system, own)?;
    all.values.remove(HOME_USERS_OPTION);

    for user in home_users(context, cache_use).map_err(SettingsError::Evaluate)? {
        let tree = OptionSource::HomeManager(user.clone());

        match values(context, cache_use, &tree) {
            Ok(answer) => all.add(&tree, answer)?,
            Err(error) if error.is_cancelled() => return Err(SettingsError::Evaluate(error)),
            Err(error) => {
                log::warn!("cannot read the settings of {user}: {error}");
                all.unread.insert(user);
            }
        }
    }

    Ok(all)
}

fn home_users(
    EvalContext { nix, target, cache }: EvalContext<'_>,
    cache_use: CacheUse,
) -> Result<Vec<UserName>, FlakeError> {
    if let Some(users) = cache.home_users().filter(|_| cache_use == CacheUse::Reuse) {
        return Ok(users);
    }

    Ok(drakeflake_flake::home_manager_users(nix, target)?.unwrap_or_default())
}

fn values(
    context: EvalContext<'_>,
    cache_use: CacheUse,
    tree: &OptionSource,
) -> Result<Answer, FlakeError> {
    let cache = context.cache;

    if cache_use == CacheUse::Reuse
        && let Some(text) = cache.read(&tree_file(tree, VALUES_FILE))
    {
        let skipped = cache.read_list(&tree_file(tree, VALUES_SKIP_FILE));
        let skipped = skipped.iter().map(|entry| Skipped::from(entry.as_str()));
        return Ok((text, skipped.collect()));
    }

    // The skip list of the app belongs to the flake as it is now.
    let context = EvalContext {
        cache: &Cache::for_target_in(None, context.target),
        ..context
    };

    let (text, skipped) = values_text(context, tree, &|_, _| {});
    Ok((text?, skipped))
}

fn keep(cache: &Cache, file: &str, settings: &Settings) {
    let written = serde_json::to_string(settings)
        .map_err(std::io::Error::other)
        .and_then(|text| cache.write(file, &text));

    if let Err(error) = written {
        log::warn!("the settings of a commit are not cached: {error}");
        return;
    }

    for old in cache.newest(COMMIT_PREFIX).iter().skip(COMMITS_CACHED) {
        cache.remove(old).ok();
    }
}

#[cfg(test)]
mod tests;
