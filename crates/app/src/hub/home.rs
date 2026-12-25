use core::str::FromStr as _;
use std::sync::Arc;
use std::time::Instant;

use drakeflake_evaluate::cache::{
    HOME_FILE_PREFIX, HOME_OPTIONS_SUFFIX, HOME_USERS_FILE, HOME_VALUES_SUFFIX, SKIP_SUFFIX,
};
use drakeflake_evaluate::{Cache, EvalContext, evaluate_values, parse_json};
use drakeflake_flake::{FlakeError, SystemKind};
use drakeflake_fs::fnv1a_hex;
use drakeflake_render::UserName;
use drakeflake_store::{OptionIndex, ValueSnapshot};

use super::load::{Loader, log_step_failure};
use super::{Hub, OptionsMsg, SystemMsg, steps};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeCache {
    Cached,
    Evaluate,
}

#[derive(Debug)]
pub struct HomeFiles<'a> {
    pub(super) user: &'a UserName,
    pub(super) docs: String,
    pub(super) values: String,
    pub(super) docs_key: String,
    pub(super) docs_skip: String,
    pub(super) values_skip: String,
}

impl<'a> HomeFiles<'a> {
    pub fn of(user: &'a UserName) -> Self {
        let key = format!("{HOME_FILE_PREFIX}{}", fnv1a_hex(user.as_str().as_bytes()));

        Self {
            user,
            docs: format!("{key}{HOME_OPTIONS_SUFFIX}"),
            values: format!("{key}{HOME_VALUES_SUFFIX}"),
            docs_key: format!("{key}-options-key"),
            docs_skip: format!("{key}-options{SKIP_SUFFIX}"),
            values_skip: format!("{key}-values{SKIP_SUFFIX}"),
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
            .then(|| cache.read_parsed(HOME_USERS_FILE, |text| serde_json::from_str(text)))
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

        // An older list must not stay behind when the new one cannot be written.
        _ = self.save_to_cache(cache, || {
            cache.remove(HOME_USERS_FILE).is_ok()
                && cache.write_list(HOME_USERS_FILE, &users).is_ok()
        });
        Ok(users)
    }

    pub(super) fn refresh_home(&self, user: &UserName, data: HomeCache) -> bool {
        let cache = &self.caches.for_target(self.target);
        let files = HomeFiles::of(user);
        let started = Instant::now();

        let Some(epoch) = self.session.next_home_epoch(self.generation) else {
            return false;
        };

        if !self.post_home_for(user, vec![OptionsMsg::HomeReset { epoch }]) {
            return false;
        }

        let (docs, values) = self.home_data(cache, &files, data);

        if !self.is_current() {
            return false;
        }

        let index = parse_json(docs, OptionIndex::from_str);
        let snapshot = parse_json(values, ValueSnapshot::from_str);

        match (index, snapshot) {
            (Ok((docs_text, index)), Ok((values_text, snapshot))) => {
                log::info!(
                    "home manager options of {user} loaded ({} values) in {:.1?}",
                    snapshot.len(),
                    started.elapsed()
                );
                let saved = self.save_to_cache(cache, || {
                    cache.write(&files.docs, &docs_text).is_ok()
                        && cache.write(&files.values, &values_text).is_ok()
                        && match self.session.index_key() {
                            Some(key) => cache.write(&files.docs_key, &key),
                            None => cache.remove(&files.docs_key),
                        }
                        .is_ok()
                });

                self.post_home_for(
                    user,
                    vec![
                        OptionsMsg::Index(Arc::new(index)),
                        OptionsMsg::Snapshot(Arc::new(snapshot)),
                    ],
                ) && saved
            }
            (Err(error), _) | (_, Err(error)) => {
                log_step_failure(&format!("home manager options of {user}"), &error);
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

    fn home_data(
        &self,
        cache: &Cache,
        files: &HomeFiles<'_>,
        data: HomeCache,
    ) -> (Result<String, FlakeError>, Result<String, FlakeError>) {
        let (nix, target) = (self.nix, self.target);

        let user = files.user.as_str();
        let index_key = self.session.index_key();
        let reuse = data == HomeCache::Cached;
        let docs_current =
            reuse || (index_key.is_some() && cache.read(&files.docs_key) == index_key);

        let cached_docs = docs_current.then(|| cache.read(&files.docs)).flatten();
        let cached_values = reuse.then(|| cache.read(&files.values)).flatten();
        log::debug!(
            "home manager options of {user}: docs cached {}, values cached {}",
            cached_docs.is_some(),
            cached_values.is_some()
        );

        let (cached_docs, cached_values) = match (cached_docs, cached_values) {
            (Some(docs), Some(values)) => return (Ok(docs), Ok(values)),
            missing => missing,
        };

        let _activity = self
            .console
            .activity("home", format!("Reading Home Manager options of {user}…"));

        let tree = drakeflake_flake::OptionSource::HomeManager(user.into());

        steps::join(
            nix,
            |half| {
                cached_docs.map_or_else(
                    || {
                        self.console
                            .evaluate_skipping(cache, &files.docs_skip, None, |skips| {
                                drakeflake_flake::eval_options_doc(half, target, &tree, skips)
                            })
                            .0
                    },
                    Ok,
                )
            },
            || {
                cached_values.map_or_else(
                    || {
                        let context = EvalContext { nix, target, cache };

                        evaluate_values(context, &tree, &files.values_skip, &|_, _| {}).0
                    },
                    Ok,
                )
            },
        )
    }
}

pub(super) fn select_user(hub: &Arc<Hub>, user: UserName) {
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
