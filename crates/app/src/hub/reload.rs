//! The generated files only assign values, so declarations and the package set stay.

mod error;
mod fingerprint;
mod names;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use drakeflake_evaluate::Cache;
use drakeflake_evaluate::cache::{HOME_USERS_FILE, Refresh, VALUES_FILE};
use drakeflake_flake::{Nix, OptionSource};
use drakeflake_plan::ManagedState;
use drakeflake_render::{OptionName, UserName};
use drakeflake_store::ValueSnapshot;
use error::MergeError;
use fingerprint::{Basis, adopt_if_unchanged, fingerprint_of};
pub(super) use fingerprint::{adopt_fingerprint, flake_matches_cache};
pub(super) use names::HOME_PREFIX;
use names::{HOME_USERS, Layout, changed_options, same_modules, same_overlays, split_names};
use serde_json::{Map, Value};

use super::home::{HomeCache, HomeFiles};
use super::load::{Loader, forget_skips};
use super::services::Services;
use super::system::module_kind;
use super::{Hub, OptionsMsg, import, steps, target};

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

        // Settings of Home Manager can add or remove a user.
        let users_kept = !system
            .iter()
            .any(|name| name.as_str().starts_with(HOME_USERS))
            || cache.remove(HOME_USERS_FILE).is_ok();

        let evaluated = steps::run(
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
        );

        evaluated && users_kept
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

            let tree = OptionSource::from(self.target.kind);
            drakeflake_flake::selected_values(self.nix, self.target, &tree, names)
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

            let tree = OptionSource::HomeManager(user.clone());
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
                    self.post_home_for(user, vec![OptionsMsg::Snapshot(Arc::new(snapshot))]);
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
    services
        .session
        .load_managed(path)
        .inspect_err(|error| log::debug!("previous settings unknown: {error}"))
        .ok()
        .map(|written| BeforeWrite {
            fingerprint,
            state: written,
        })
}

/// `own` are options that a file of the user sets now, or no longer.
pub(super) fn reload_after_write(
    hub: &Arc<Hub>,
    nix: &Nix,
    previous: Option<BeforeWrite>,
    applied: ManagedState,
    own: Vec<OptionName>,
) {
    let (generation, target) = hub
        .session()
        .read(|state| (state.generation, state.target.clone()));

    let Some(target) = target else {
        return;
    };

    target::check(hub.services(), nix, generation, &target);

    let layout = if hub.session().note_written_layout() {
        Layout::Moved
    } else {
        Layout::Same
    };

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
            .filter(|previous| {
                same_modules(previous, &applied) && same_overlays(previous, &applied)
            })
            .map(|previous| {
                let mut names =
                    changed_options(&previous, &applied, layout, module_kind(target.kind));

                names.extend(own);
                names
            });

        let merged = changed.is_some();
        let forgotten = forget_skips(refresh.as_ref(), before.as_deref());

        let complete = changed.map_or_else(
            || {
                log::info!("the cache was not current before the write, or a module changed. Evaluating all values");
                loader.reload_everything(&cache)
            },
            |names| loader.reload_changed(&cache, names),
        );

        if complete {
            let basis = if merged && forgotten {
                Basis::Current
            } else {
                Basis::Stale
            };

            adopt_if_unchanged(&loader, refresh, basis, before.as_deref());
        }

        import::confirm(hub.services(), job_nix, generation, &target);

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
    let snapshot = merged
        .parse::<ValueSnapshot>()
        .map_err(MergeError::Snapshot)?;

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
