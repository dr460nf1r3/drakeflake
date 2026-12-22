mod guard;

use core::str::FromStr as _;
use std::sync::Arc;
use std::time::Instant;

use drakeflake_evaluate::cache::{
    INSTALLED_FILE, OPTIONS_FILE, PACKAGES_FILE, Refresh, VALUES_FILE,
};
use drakeflake_evaluate::{Cache, EvaluateError};
use drakeflake_flake::{Nix, Target, same_flake};
use drakeflake_render::PackageAttr;
use drakeflake_store::{OptionIndex, PackageIndex, ValueSnapshot};
use guard::forget_home_values;
pub use guard::{CacheLock, forget_skips};

use super::console::Console;
use super::evaluation::Evaluation;
use super::home::HomeCache;
use super::ids::{LoadGeneration, ReloadNumber};
use super::services::Services;
use super::session::{LoadStart, Session};
use super::target::{self, Requested};
use super::{
    CacheRoot, CacheUse, ChangesMsg, Hub, Mailboxes, OptionsMsg, PackagesMsg, Staged, steps,
};

#[derive(Clone, Copy)]
pub struct Loader<'a> {
    pub(super) session: &'a Session,
    pub(super) console: &'a Console,
    pub(super) mail: &'a Mailboxes,
    pub(super) caches: &'a CacheRoot,
    pub(super) nix: &'a Nix,
    pub(super) generation: LoadGeneration,
    pub(super) target: &'a Target,
    pub(super) reload: Option<(&'a Evaluation, ReloadNumber)>,
    pub(super) cache_lock: CacheLock,
}

#[derive(Debug, Clone, Copy)]
pub enum IndexKey<'a> {
    /// The cached index was built from the same option declarations.
    Reusable,
    Rebuild(Option<&'a str>),
}

struct Identity {
    fingerprint: Option<String>,
    index_key: Option<String>,
}

impl<'a> Loader<'a> {
    pub const fn new(
        services: Services<'a>,
        nix: &'a Nix,
        generation: LoadGeneration,
        target: &'a Target,
    ) -> Self {
        Self {
            session: services.session,
            console: services.console,
            mail: services.mail,
            caches: services.caches,
            nix,
            generation,
            target,
            reload: None,
            cache_lock: CacheLock::Free,
        }
    }

    pub const fn with_nix(self, nix: &'a Nix) -> Self {
        Self { nix, ..self }
    }

    pub const fn for_reload(self, evaluation: &'a Evaluation, number: ReloadNumber) -> Self {
        Self {
            reload: Some((evaluation, number)),
            ..self
        }
    }

    pub fn is_current(&self) -> bool {
        self.session.is_current(self.generation)
            && self
                .reload
                .is_none_or(|(evaluation, number)| evaluation.reload_is_current(number))
    }

    pub fn post(&self, post: impl FnOnce(&Mailboxes)) -> bool {
        self.unless_reloaded(|| {
            self.session
                .post_if_current(self.generation, || post(self.mail))
        })
    }

    /// Console lines of a superseded load are dropped like its mail.
    pub fn warn(&self, line: String) -> bool {
        self.tell(|console| console.warn(line))
    }

    pub fn log(&self, line: String) -> bool {
        self.tell(|console| console.log(line))
    }

    fn tell(&self, show: impl FnOnce(&Console)) -> bool {
        self.unless_reloaded(|| {
            self.session
                .post_if_current(self.generation, || show(self.console))
        })
    }

    pub fn unless_reloaded(&self, then: impl FnOnce() -> bool) -> bool {
        match self.reload {
            Some((evaluation, number)) => evaluation.while_reload_is(number, then) == Some(true),
            None => then(),
        }
    }

    fn load_data(self, cache: &Cache, cache_use: CacheUse) {
        let started = Instant::now();

        let Ok(refresh) = self.begin_refresh(cache) else {
            return;
        };

        let index_shown = match cache_use {
            CacheUse::Rebuild => {
                if let Some(refresh) = &refresh {
                    refresh
                        .clear()
                        .unwrap_or_else(|error| log::warn!("cannot clear the cache: {error}"));
                }

                false
            }
            CacheUse::Reuse => self.load_cached(cache),
        };

        let Identity {
            fingerprint,
            index_key,
        } = self.identify();

        let fingerprint = fingerprint.as_deref();
        let unchanged = cache_use == CacheUse::Reuse
            && fingerprint.is_some()
            && refresh.as_ref().and_then(Refresh::previous) == fingerprint;

        if unchanged {
            // Restored even when superseded, so the next load still finds the cache current.
            if let (Some(refresh), Some(fingerprint)) = (refresh, fingerprint) {
                match refresh.commit(fingerprint) {
                    Ok(()) => _ = self.session.mark_fresh(self.generation, Some(fingerprint)),
                    Err(error) => log::warn!("cannot save the configuration fingerprint: {error}"),
                }
            }

            self.load_unchanged(cache, fingerprint);
            log::info!("load finished from the cache in {:.1?}", started.elapsed());
            return;
        }

        let index =
            if index_shown && drakeflake_evaluate::options_reusable(cache, index_key.as_deref()) {
                IndexKey::Reusable
            } else {
                IndexKey::Rebuild(index_key.as_deref())
            };

        let forgotten =
            forget_skips(refresh.as_ref(), fingerprint) && forget_home_values(refresh.as_ref());

        let holding = self.holding(refresh.as_ref());
        let complete = holding.evaluate_all(cache, index, fingerprint) && forgotten;

        if complete {
            self.commit(refresh, fingerprint);
        } else {
            log::debug!("evaluation incomplete, the configuration fingerprint is not saved");
        }

        log::info!(
            "load finished in {:.1?} (complete {complete})",
            started.elapsed()
        );
    }

    fn evaluate_all(self, cache: &Cache, index: IndexKey<'_>, fingerprint: Option<&str>) -> bool {
        steps::run(
            self.nix,
            vec![
                steps::Step::new("options", steps::Urgency::Urgent, |step| {
                    self.with_nix(step).refresh_options_index(cache, index)
                }),
                steps::Step::new("installed", steps::Urgency::Urgent, |step| {
                    self.with_nix(step).refresh_installed(cache)
                }),
                steps::Step::new("values", steps::Urgency::Urgent, |step| {
                    self.with_nix(step).refresh_snapshot(cache)
                }),
                steps::Step::new("packages", steps::Urgency::Normal, |step| {
                    self.with_nix(step).refresh_packages(cache)
                }),
                steps::Step::new("home-manager", steps::Urgency::Normal, |step| {
                    self.with_nix(step).load_home(HomeCache::Evaluate)
                }),
                steps::Step::new("package-sets", steps::Urgency::Normal, |step| {
                    self.with_nix(step).load_package_sets(cache, fingerprint);
                    true
                }),
            ],
        )
    }

    fn identify(&self) -> Identity {
        let activity = self
            .console
            .activity("target", "Checking for configuration changes…");

        let nar_hash = drakeflake_flake::locked_nar_hash(self.nix, self.target)
            .inspect_err(|error| log::warn!("cannot fingerprint the configuration: {error}"))
            .ok();

        let fingerprint = nar_hash.as_deref().and_then(|nar_hash| {
            drakeflake_flake::fingerprint_from(self.nix, self.target, nar_hash)
                .inspect_err(|error| log::warn!("cannot fingerprint the configuration: {error}"))
                .ok()
        });

        let index_key = drakeflake_flake::option_index_key(
            self.nix,
            self.target,
            &self.session.generated_paths_of(&self.target.flake),
            nar_hash.as_deref(),
        );

        drop(activity);

        log::debug!("configuration fingerprint {fingerprint:?}, option index key {index_key:?}");
        self.session
            .set_index_key(self.generation, index_key.as_deref());
        Identity {
            fingerprint,
            index_key,
        }
    }

    fn load_unchanged(self, cache: &Cache, fingerprint: Option<&str>) {
        self.log(
            "The configuration is unchanged since the last evaluation. Using cached data."
                .to_owned(),
        );
        steps::run(
            self.nix,
            vec![
                steps::Step::new("home-manager", steps::Urgency::Normal, |step| {
                    self.with_nix(step).load_home(HomeCache::Cached)
                }),
                steps::Step::new("package-sets", steps::Urgency::Normal, |step| {
                    self.with_nix(step).load_package_sets(cache, fingerprint);
                    true
                }),
            ],
        );
    }

    fn load_cached(&self, cache: &Cache) -> bool {
        let installed = cache.read_list(INSTALLED_FILE);

        if !installed.is_empty() {
            self.post(|mail| {
                mail.packages.post(PackagesMsg::Installed(
                    installed.into_iter().map(PackageAttr::from).collect(),
                ));
            });
        }

        let options = cache.read_parsed(OPTIONS_FILE, OptionIndex::from_str);
        let index_shown = options.is_some();

        if let Some(options) = options {
            self.post(|mail| mail.post_options(OptionsMsg::Index(Arc::new(options))));
        }

        if let Some(snapshot) = cache.read_parsed(VALUES_FILE, ValueSnapshot::from_str) {
            self.post(|mail| mail.post_options(OptionsMsg::Snapshot(Arc::new(snapshot))));
        }

        if let Some(index) = cache.read_parsed(PACKAGES_FILE, PackageIndex::from_str) {
            self.post(|mail| mail.packages.post(PackagesMsg::Index(Arc::new(index))));
        }

        index_shown
    }
}

#[derive(Debug)]
pub struct LoadRequest {
    pub flake: String,
    pub preferred_host: Option<String>,
    pub managed_setting: Option<String>,
    pub cache_use: CacheUse,
}

pub fn start(hub: &Arc<Hub>, request: LoadRequest) {
    let LoadRequest {
        flake,
        preferred_host,
        managed_setting,
        cache_use,
    } = request;

    let LoadStart {
        generation,
        same_system,
        token,
    } = hub.session().begin_load(managed_setting, |current| {
        is_same_system(current, &flake, preferred_host.as_deref())
    });

    log::info!(
        "loading flake {flake} (host {}, cache {cache_use:?})",
        preferred_host.as_deref().unwrap_or("auto")
    );
    log::debug!("load generation {generation}, same system {same_system}");

    hub.console().clear_activities();
    hub.mail().post_options(OptionsMsg::Reset);
    hub.mail().post_home(OptionsMsg::Reset);
    hub.mail().packages.post(PackagesMsg::Reset);

    let staged = if same_system {
        Staged::Keep
    } else {
        Staged::Drop
    };

    hub.mail().changes.post(ChangesMsg::Reset(staged));

    hub.spawn_background("loader", move |hub, nix| {
        let nix = &nix.with_cancel(token);
        let services = hub.services();

        if let Some(target) = target::resolve(
            services,
            nix,
            generation,
            Requested {
                flake: &flake,
                preferred_host: preferred_host.as_deref(),
                cache_use,
            },
        ) {
            let cache = services.caches.for_target(&target);
            Loader::new(services, nix, generation, &target).load_data(&cache, cache_use);
        }
    });
}

pub fn restart(hub: &Arc<Hub>) {
    let (target, managed_setting) = hub
        .session()
        .read(|state| (state.target.clone(), state.managed_setting.clone()));

    let Some(target) = target else {
        log::debug!("no load to restart: no system is loaded");
        return;
    };

    log::info!("restarting the load of {}#{}", target.flake, target.host);
    start(
        hub,
        LoadRequest {
            flake: target.flake,
            preferred_host: Some(target.host.to_string()),
            managed_setting,
            cache_use: CacheUse::Reuse,
        },
    );
}

fn is_same_system(current: Option<&Target>, flake: &str, preferred_host: Option<&str>) -> bool {
    current.is_some_and(|target| {
        same_flake(&target.flake, flake) && preferred_host.is_none_or(|host| host == target.host)
    })
}

pub fn log_step_failure(what: &str, error: &EvaluateError) {
    if error.is_cancelled() {
        log::debug!("{what} failed: {error} (replaced by a newer load)");
    } else {
        log::error!("{what} failed: {error}");
    }
}

#[cfg(test)]
mod tests;
