//! The generated files only assign values, so declarations and the package set stay.

mod error;
mod names;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use drakeflake_evaluate::Cache;
use drakeflake_evaluate::cache::{FINGERPRINT_FILE, Refresh, VALUES_FILE};
use drakeflake_flake::{Nix, OptionTree, Target};
use drakeflake_plan::ManagedState;
use drakeflake_render::{OptionName, UserName};
use drakeflake_store::ValueSnapshot;
use error::MergeError;
pub(super) use names::HOME_PREFIX;
use names::{changed_options, split_names};
use serde_json::{Map, Value};

use super::home::{HomeCache, HomeFiles};
use super::ids::LoadGeneration;
use super::load::{Loader, forget_skips};
use super::services::Services;
use super::{CacheRoot, Hub, OptionsMsg, steps, target};

impl Loader<'_> {
    fn reload_everything(&self, cache: &Cache) -> bool {
        steps::run(
            self.nix,
            vec![
                steps::Step::new("installed", steps::Urgency::Urgent, |step| {
                    self.with_nix(step).refresh_installed(cache)
                }),
                steps::Step::new("values", steps::Urgency::Urgent, |step| {
                    self.with_nix(step).refresh_snapshot(cache)
                }),
                steps::Step::new("home-manager", steps::Urgency::Normal, |step| {
                    self.with_nix(step).load_home(HomeCache::Evaluate)
                }),
            ],
        )
    }

    fn reload_changed(&self, cache: &Cache, names: BTreeSet<OptionName>) -> bool {
        let (system, homes) = split_names(names);
        log::info!(
            "re-evaluating {} changed options ({} of Home Manager users)",
            system.len(),
            homes.values().map(Vec::len).sum::<usize>()
        );
        log::debug!("changed options: {system:?} {homes:?}");

        steps::run(
            self.nix,
            vec![
                steps::Step::new("installed", steps::Urgency::Urgent, |step| {
                    self.with_nix(step).refresh_installed(cache)
                }),
                steps::Step::new("values", steps::Urgency::Urgent, |step| {
                    self.with_nix(step).refresh_selected(cache, &system)
                }),
                steps::Step::new("home-manager", steps::Urgency::Urgent, |step| {
                    self.with_nix(step).refresh_home_selected(cache, &homes)
                }),
            ],
        )
    }

    fn refresh_selected(&self, cache: &Cache, names: &[OptionName]) -> bool {
        if names.is_empty() {
            return true;
        }

        let result = {
            let _activity = self.console.activity(
                "values",
                format!("Updating {} changed option values…", names.len()),
            );

            drakeflake_flake::selected_values(self.nix, self.target, &OptionTree::System, names)
        };

        if !self.is_current() {
            return false;
        }

        let fresh = match result {
            Ok(fresh) => fresh,
            Err(error) if error.is_cancelled() => return false,
            Err(error) => {
                self.warn(format!(
                    "Could not update the changed option values ({error}). Evaluating all of them"
                ));
                return self.refresh_snapshot(cache);
            }
        };

        match merge_into(cache, VALUES_FILE, &fresh, names) {
            Ok(snapshot) => {
                self.post(|mail| mail.post_options(OptionsMsg::Snapshot(Arc::new(snapshot))))
            }
            Err(error) => {
                self.warn(format!(
                    "Could not update the changed option values ({error}). Evaluating all of them"
                ));
                self.refresh_snapshot(cache)
            }
        }
    }

    fn refresh_home_selected(
        &self,
        cache: &Cache,
        homes: &BTreeMap<UserName, Vec<OptionName>>,
    ) -> bool {
        let selected = self.session.home_user();
        let mut complete = true;

        for (user, names) in homes {
            let files = HomeFiles::of(user);

            if selected.as_ref() != Some(user) {
                log::debug!("dropping the cached Home Manager values of {user}");
                complete &= cache.remove(&files.values).is_ok();
                continue;
            }

            let tree = OptionTree::HomeManager(user.clone());
            let result = drakeflake_flake::selected_values(self.nix, self.target, &tree, names);

            if !self.is_current() {
                return false;
            }

            let fresh = match result {
                Ok(fresh) => fresh,
                Err(error) if error.is_cancelled() => return false,
                Err(error) => {
                    self.warn(format!(
                        "Could not update the changed Home Manager values of {user} ({error}). Evaluating all of them"
                    ));
                    complete &= self.refresh_home(user, HomeCache::Evaluate);
                    continue;
                }
            };

            match merge_into(cache, &files.values, &fresh, names) {
                Ok(snapshot) => {
                    self.post(|mail| mail.post_home(OptionsMsg::Snapshot(Arc::new(snapshot))));
                }
                Err(error) => {
                    self.warn(format!(
                        "Could not update the changed Home Manager values of {user} ({error}). Evaluating all of them"
                    ));
                    complete &= self.refresh_home(user, HomeCache::Evaluate);
                }
            }
        }

        complete
    }
}

/// The cached values were current for `fingerprint` right before `state` was written.
#[derive(Clone)]
pub(super) struct BeforeWrite {
    pub fingerprint: String,
    pub state: ManagedState,
}

pub(super) fn state_before_write(
    services: Services<'_>,
    nix: &Nix,
    path: &Path,
) -> Option<BeforeWrite> {
    let (target, fresh) = services
        .session
        .read(|state| (state.target.clone(), state.fresh.clone()));

    let target = target?;
    let fresh =
        fresh.filter(|fresh| flake_matches_cache(fresh.as_str(), services.caches, nix, &target));

    log::debug!(
        "cache current before writing {}: {}",
        path.display(),
        fresh.is_some()
    );

    let fingerprint = fresh?;
    drakeflake_file::load_state(path)
        .inspect_err(|error| log::debug!("previous settings unknown: {error}"))
        .ok()
        .map(|written| BeforeWrite {
            fingerprint,
            state: written,
        })
}

pub(super) fn flake_matches_cache(
    fresh: &str,
    cache_root: &CacheRoot,
    nix: &Nix,
    target: &Target,
) -> bool {
    let cache = cache_root.for_target(target);
    let cached =
        cache.read(FINGERPRINT_FILE).as_deref() == Some(fresh) && cache.read(VALUES_FILE).is_some();

    cached
        && drakeflake_flake::fingerprint(nix, target)
            .inspect_err(|error| log::warn!("cannot fingerprint the configuration: {error}"))
            .is_ok_and(|now| now == fresh)
}

/// The write left every value alone, so the data cached for `expected` holds for the new flake.
pub(super) fn adopt_fingerprint(
    services: Services<'_>,
    generation: LoadGeneration,
    nix: &Nix,
    target: &Target,
    expected: &str,
) {
    let Some(fingerprint) = fingerprint_of(nix, target) else {
        return;
    };

    match services
        .caches
        .for_target(target)
        .adopt(expected, &fingerprint)
    {
        Ok(true) => _ = services.session.mark_fresh(generation, Some(&fingerprint)),
        Ok(false) => log::debug!("the cache changed meanwhile, its fingerprint is not adopted"),
        Err(error) => log::debug!("the fingerprint is not adopted: {error}"),
    }
}

fn fingerprint_of(nix: &Nix, target: &Target) -> Option<String> {
    drakeflake_flake::fingerprint(nix, target)
        .inspect_err(|error| log::warn!("cannot fingerprint the configuration: {error}"))
        .ok()
}

/// Only a reload that merged into values current for the flake before the write may mark the
/// cache current, and only when no write happened while it ran.
fn adopt_if_unchanged(
    loader: &Loader<'_>,
    refresh: Option<Refresh<'_>>,
    merged: bool,
    before: Option<&str>,
) {
    if !merged {
        log::debug!("the reload did not start from current data, its fingerprint is not adopted");
        return;
    }

    let after = fingerprint_of(loader.nix, loader.target);

    if before.is_none() || before != after.as_deref() {
        log::debug!("the configuration changed during the reload, its fingerprint is not adopted");
        return;
    }

    if !loader.commit(refresh, after.as_deref()) {
        log::debug!("a newer load or reload replaced this one, its fingerprint is not adopted");
    }
}

pub(super) fn reload_after_write(
    hub: &Arc<Hub>,
    nix: &Nix,
    previous: Option<BeforeWrite>,
    applied: ManagedState,
) {
    let (generation, target) = hub
        .session()
        .read(|state| (state.generation, state.target.clone()));

    let Some(target) = target else {
        return;
    };

    target::check(hub.services(), nix, generation, &target);

    let moved = hub.session().note_written_layout();
    let token = hub.session().scoped_token();
    let number = hub.evaluation().begin_reload(token.clone());

    hub.spawn_background("reload", move |hub, job_nix| {
        let job_nix = &job_nix.with_cancel(token);
        let loader = Loader::new(hub.services(), job_nix, generation, &target)
            .for_reload(hub.evaluation(), number);

        let before = fingerprint_of(job_nix, &target);

        let cache = hub.caches().for_target(&target);
        let Ok(refresh) = loader.begin_refresh(&cache) else {
            return;
        };

        let loader = loader.holding(refresh.as_ref());

        let started = Instant::now();
        let changed = merge_base(previous, refresh.as_ref())
            .map(|previous| changed_options(&previous, &applied, moved));

        let merged = changed.is_some();
        let forgotten = forget_skips(refresh.as_ref(), before.as_deref());

        let complete = changed.map_or_else(
            || {
                log::info!("the cache was not current before the write. Evaluating all values");
                loader.reload_everything(&cache)
            },
            |names| loader.reload_changed(&cache, names),
        );

        if complete {
            adopt_if_unchanged(&loader, refresh, merged && forgotten, before.as_deref());
        }

        log::info!(
            "values updated after the write in {:.1?} (complete {complete})",
            started.elapsed()
        );
    });
}

/// Another evaluation may have replaced the cached values between the write and the lock.
fn merge_base(
    previous: Option<BeforeWrite>,
    refresh: Option<&Refresh<'_>>,
) -> Option<ManagedState> {
    let found = refresh.and_then(Refresh::previous);

    previous
        .filter(|previous| found == Some(previous.fingerprint.as_str()))
        .map(|previous| previous.state)
}

fn merge_into(
    cache: &Cache,
    name: &str,
    fresh: &str,
    requested: &[OptionName],
) -> Result<ValueSnapshot, MergeError> {
    let cached = cache
        .read(name)
        .ok_or_else(|| MergeError::NotCached(name.to_owned()))?;

    let merged = merge_snapshot_text(&cached, fresh, requested)?;
    let snapshot = ValueSnapshot::from_json_str(&merged).map_err(MergeError::Snapshot)?;

    cache
        .write(name, &merged)
        .map_err(|source| MergeError::Write {
            name: name.to_owned(),
            source,
        })?;
    Ok(snapshot)
}

fn merge_snapshot_text(
    cached: &str,
    fresh: &str,
    requested: &[OptionName],
) -> Result<String, MergeError> {
    let parse = |text: &str, what: &'static str| {
        serde_json::from_str::<Map<String, Value>>(text)
            .map_err(|source| MergeError::NotAnObject { what, source })
    };

    let mut merged = parse(cached, "cached")?;
    let fresh = parse(fresh, "updated")?;
    for name in requested {
        if !fresh.contains_key(name.as_str()) {
            merged.remove(name.as_str());
        }
    }

    merged.extend(fresh);

    Ok(Value::Object(merged).to_string())
}

#[cfg(test)]
mod tests;
