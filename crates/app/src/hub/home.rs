use std::sync::Arc;
use std::time::Instant;

use drakeflake_evaluate::{Cache, EvalContext, EvaluateError, Evaluated, Fresh};
use drakeflake_flake::{FlakeError, OptionSource, SystemKind};
use drakeflake_render::UserName;
use drakeflake_store::{OptionIndex, ValueSnapshot};

use super::load::{Loader, log_step_failure};
use super::{Hub, OptionsMsg, SystemMsg, steps};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HomeCache {
    Cached,
    Evaluate,
}

enum Answer<T> {
    Cached(T),
    Fresh(Fresh<T>),
}

impl<T> Answer<T> {
    fn cached_or(
        cached: Option<T>,
        evaluate: impl FnOnce() -> Evaluated<Fresh<T>>,
    ) -> Result<Self, EvaluateError> {
        cached.map_or_else(
            || evaluate().result.map(Self::Fresh),
            |known| Ok(Self::Cached(known)),
        )
    }

    /// What the cache does not hold yet.
    const fn fresh(&self) -> Option<&Fresh<T>> {
        match self {
            Self::Cached(_) => None,
            Self::Fresh(fresh) => Some(fresh),
        }
    }

    fn into_parsed(self) -> T {
        match self {
            Self::Cached(parsed) => parsed,
            Self::Fresh(fresh) => fresh.into_parsed(),
        }
    }
}

impl Loader<'_> {
    pub(super) fn load_home(&self, data: HomeCache) -> bool {
        let cache = &self.caches.for_target(self.target);

        let users = match self.home_users(cache, data) {
            Ok(users) => users,
            Err(error) if !self.is_current() || error.is_cancelled() => {
                log::debug!("Home Manager check of a superseded load ended: {error}");
                return false;
            }
            Err(error) => {
                self.console
                    .warn(format!("Could not check for Home Manager: {error}"));
                self.post(|mail| {
                    mail.system.post(SystemMsg::HomeUsers {
                        users: Vec::new(),
                        selected: None,
                        error: Some(error.to_string()),
                    });
                });
                return false;
            }
        };

        let previous = self.session.home_user();
        let Some(user) = pick_home_user(
            &users,
            previous,
            std::env::var("USER").ok().map(UserName::from),
        ) else {
            return self.post(|mail| {
                mail.system.post(SystemMsg::HomeUsers {
                    users: Vec::new(),
                    selected: None,
                    error: None,
                });
            });
        };

        log::debug!("home manager users {users:?}, selected {user:?}");
        if !self.session.select_home_user(self.generation, user.clone()) {
            return false;
        }

        self.post(|mail| {
            mail.system.post(SystemMsg::HomeUsers {
                users,
                selected: Some(user.clone()),
                error: None,
            });
        });

        self.refresh_home(&user, data)
    }

    fn home_users(&self, cache: &Cache, data: HomeCache) -> Result<Vec<UserName>, FlakeError> {
        let cached = (data == HomeCache::Cached)
            .then(|| cache.home_users())
            .flatten();

        if let Some(users) = cached {
            log::debug!("home manager users from the cache");
            return Ok(users);
        }

        if self.target.kind == SystemKind::Home {
            return Ok(Vec::new());
        }

        let users =
            drakeflake_flake::home_manager_users(self.nix, self.target)?.unwrap_or_default();

        _ = self.save_to_cache(cache, || cache.store_home_users(&users));
        Ok(users)
    }

    pub(super) fn refresh_home(&self, user: &UserName, data: HomeCache) -> bool {
        let cache = &self.caches.for_target(self.target);
        let tree = OptionSource::HomeManager(user.clone());
        let index_key = self.session.index_key();
        let started = Instant::now();

        let Some(epoch) = self.session.next_home_epoch(self.generation) else {
            return false;
        };

        if !self.post_home_for(user, vec![OptionsMsg::HomeReset { epoch }]) {
            return false;
        }

        let answers = self.home_answers(cache, user, index_key.as_deref(), data);

        if !self.is_current() {
            return false;
        }

        match answers {
            (Ok(index), Ok(values)) => {
                let saved = self.save_to_cache(cache, || {
                    index.fresh().is_none_or(|index| {
                        cache
                            .store_options(&tree, index, index_key.as_deref())
                            .saved
                    }) && values
                        .fresh()
                        .is_none_or(|values| cache.store_values(&tree, values))
                });

                let snapshot = values.into_parsed();
                log::info!(
                    "home manager options of {user} loaded ({} values) in {:.1?}",
                    snapshot.len(),
                    started.elapsed()
                );

                self.post_home_for(
                    user,
                    vec![
                        OptionsMsg::Index(Arc::new(index.into_parsed())),
                        OptionsMsg::Snapshot(Arc::new(snapshot)),
                    ],
                ) && saved
            }
            (Err(error), _) | (_, Err(error)) => {
                log_step_failure(&format!("home manager options of {user}"), &error);
                self.explain(error.output());
                self.post_home_for(user, vec![OptionsMsg::IndexError(error.to_string())]);
                false
            }
        }
    }

    pub(super) fn post_home_for(&self, user: &UserName, messages: Vec<OptionsMsg>) -> bool {
        let posted = self.unless_reloaded(|| {
            self.session.while_home_user_is(user, || {
                for message in messages {
                    self.mail.post_home(message);
                }
            })
        });

        if !posted {
            log::debug!("home manager options of {user} dropped: another user is selected");
        }

        posted
    }

    fn home_answers(
        &self,
        cache: &Cache,
        user: &UserName,
        index_key: Option<&str>,
        data: HomeCache,
    ) -> (
        Result<Answer<OptionIndex>, EvaluateError>,
        Result<Answer<ValueSnapshot>, EvaluateError>,
    ) {
        let (nix, target) = (self.nix, self.target);
        let tree = &OptionSource::HomeManager(user.clone());
        let reuse = data == HomeCache::Cached;

        // Another user's options stay cached while the inputs change, so the key decides.
        let options_current = if index_key.is_some() {
            cache.options_current(tree, index_key)
        } else {
            reuse
        };

        let options = options_current.then(|| cache.options(tree)).flatten();
        let values = reuse.then(|| cache.values(tree)).flatten();
        log::debug!(
            "home manager options of {user}: options cached {}, values cached {}",
            options.is_some(),
            values.is_some()
        );

        let _activity = (options.is_none() || values.is_none()).then(|| {
            self.console
                .activity("home", format!("Reading Home Manager options of {user}…"))
        });

        steps::join(
            nix,
            |nix| {
                Answer::cached_or(options, || {
                    let context = EvalContext { nix, target, cache };
                    drakeflake_evaluate::option_index(context, tree, || {}, &|_, _| {})
                })
            },
            || {
                Answer::cached_or(values, || {
                    let context = EvalContext { nix, target, cache };
                    drakeflake_evaluate::option_values(context, tree, &|_, _| {})
                })
            },
        )
    }
}

pub fn select_user(hub: &Arc<Hub>, user: UserName) {
    let generation = hub.session().choose_home_user(user);

    let Some(target) = hub.session().target() else {
        return;
    };

    hub.spawn_background("home-manager", move |hub, nix| {
        Loader::new(hub.services(), nix, generation, &target).load_home(HomeCache::Cached);
    });
}

fn pick_home_user(
    users: &[UserName],
    previous: Option<UserName>,
    login: Option<UserName>,
) -> Option<UserName> {
    previous
        .filter(|user| users.contains(user))
        .or_else(|| login.filter(|login| users.contains(login)))
        .or_else(|| users.first().cloned())
}

#[cfg(test)]
mod tests;
