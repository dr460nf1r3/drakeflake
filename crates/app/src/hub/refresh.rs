//! Each step returns whether it produced current data, because only then may the cache be marked current.

use std::sync::Arc;
use std::time::Instant;

use drakeflake_evaluate::cache::{OPTIONS_FILE, PACKAGE_USERS_FILE, PACKAGES_FILE, VALUES_FILE};
use drakeflake_evaluate::{Cache, EvalContext, IndexedPackages, Skipped};

use super::console::Progress;
use super::load::{IndexKey, Loader, log_step_failure};
use super::{Mailboxes, OptionsMsg, PackagesMsg};

impl Loader<'_> {
    pub(super) fn refresh_options_index(&self, cache: &Cache, index_key: IndexKey<'_>) -> bool {
        let (nix, target) = (self.nix, self.target);

        let IndexKey::Rebuild(key) = index_key else {
            log::info!("option declarations unchanged, keeping the cached option index");
            return true;
        };

        let started = Instant::now();
        let evaluated = {
            let activity = self
                .console
                .activity("options", "Building the option index…");

            let fallback = format!(
                "Reading the option documentation (the {} manual could not be built)…",
                target.kind.as_str(),
            );

            let on_skip = |_: &str, count: usize| {
                activity.update(format!("{fallback} ({count} unreadable)"));
            };

            drakeflake_evaluate::option_index(
                EvalContext { nix, target, cache },
                || activity.update(fallback.clone()),
                &on_skip,
            )
        };

        let (undocumented, dropped) = split_skipped(&evaluated.skipped);

        if !undocumented.is_empty() {
            log::info!("options without a readable description: {undocumented}");
        }

        if !dropped.is_empty() {
            self.warn(format!("Skipped options that fail to evaluate: {dropped}"));
        }

        if !self.is_current() {
            return false;
        }

        match evaluated.result {
            Ok((json, index)) => {
                log::info!(
                    "option index loaded ({} KiB) in {:.1?}",
                    json.len() / 1024,
                    started.elapsed()
                );
                let changed = cache.read(OPTIONS_FILE).as_deref() != Some(json.as_str());
                let saved = drakeflake_evaluate::store_option_index(cache, &json, key);

                if changed {
                    self.post(|mail| mail.post_options(OptionsMsg::Index(Arc::new(index))));
                } else {
                    log::debug!("option index unchanged from the cache");
                }

                saved
            }
            Err(error) => {
                log_step_failure("option index", &error);
                self.post(|mail| mail.post_options(OptionsMsg::IndexError(error.to_string())));
                false
            }
        }
    }

    pub(super) fn refresh_installed(&self, cache: &Cache) -> bool {
        self.refresh_system_packages(cache) && self.refresh_package_users(cache)
    }

    fn refresh_system_packages(&self, cache: &Cache) -> bool {
        let result = {
            let _activity = self
                .console
                .activity("installed", "Reading installed packages…");

            drakeflake_flake::installed_packages(self.nix, self.target)
        };

        if !self.is_current() {
            return false;
        }

        match result {
            Ok(names) => {
                log::debug!("{} installed packages", names.len());
                let saved = drakeflake_evaluate::store_installed(cache, &names);

                self.post(|mail| {
                    mail.packages
                        .post(PackagesMsg::Installed(names.into_iter().collect()));
                });
                saved
            }
            Err(error) => {
                self.warn(format!("Could not read installed packages: {error}"));
                false
            }
        }
    }

    fn refresh_package_users(&self, cache: &Cache) -> bool {
        let result = {
            let _activity = self
                .console
                .activity("package-users", "Reading the packages of each user…");

            drakeflake_flake::package_users(self.nix, self.target)
        };

        if !self.is_current() {
            return false;
        }

        match result {
            Ok(users) => {
                let saved = cache.write_list(PACKAGE_USERS_FILE, &users).is_ok();
                self.post(|mail| mail.packages.post(PackagesMsg::Users(users)));
                saved
            }
            Err(error) => {
                self.warn(format!("Could not read the packages of each user: {error}"));

                // Everything would be read again at each start, because a broken user fails each time.
                true
            }
        }
    }

    pub(super) fn refresh_snapshot(&self, cache: &Cache) -> bool {
        let (nix, target) = (self.nix, self.target);

        let progress = Progress {
            key: "values",
            label: "Reading the current values of your options…",
        };

        let started = Instant::now();
        let evaluated = self.console.with_progress(Some(progress), |on_skip| {
            drakeflake_evaluate::option_values(EvalContext { nix, target, cache }, on_skip)
        });

        if !self.is_current() {
            return false;
        }

        match evaluated.result {
            Ok((text, snapshot)) => {
                log::info!(
                    "{} options, {} values of user-defined ones evaluated in {:.1?} ({} skipped)",
                    snapshot.option_count(),
                    snapshot.len(),
                    started.elapsed(),
                    evaluated.skipped.len()
                );
                let saved = cache.write(VALUES_FILE, &text).is_ok();
                self.post(|mail| mail.post_options(OptionsMsg::Snapshot(Arc::new(snapshot))));
                saved
            }
            Err(error) => {
                log_step_failure("option values", &error);
                self.post(|mail| mail.post_options(OptionsMsg::SnapshotError(error.to_string())));
                false
            }
        }
    }

    pub(super) fn refresh_packages(&self, cache: &Cache, sets_file: Option<&str>) -> bool {
        let (nix, target) = (self.nix, self.target);

        let progress = Progress {
            key: "packages",
            label: "Indexing the packages…",
        };

        let started = Instant::now();
        let evaluated = self.console.with_progress(Some(progress), |on_skip| {
            drakeflake_evaluate::package_index(EvalContext { nix, target, cache }, on_skip)
        });

        if !self.is_current() {
            return false;
        }

        match evaluated.result {
            Ok((text, IndexedPackages { index, sets })) => {
                log::info!(
                    "package index loaded ({} KiB, {} skipped) in {:.1?}",
                    text.len() / 1024,
                    evaluated.skipped.len(),
                    started.elapsed()
                );
                self.keep_package_sets(cache, sets_file, sets);
                self.save_changed(cache, PACKAGES_FILE, &text, |mail| {
                    mail.packages.post(PackagesMsg::Index(Arc::new(index)));
                })
            }
            Err(error) => {
                log_step_failure("package index", &error);
                self.post(|mail| {
                    mail.packages
                        .post(PackagesMsg::IndexError(error.to_string()));
                });
                false
            }
        }
    }

    /// The cache already showed identical data, so nothing new is posted.
    fn save_changed(
        &self,
        cache: &Cache,
        file: &str,
        text: &str,
        post: impl FnOnce(&Mailboxes),
    ) -> bool {
        if cache.read(file).as_deref() == Some(text) {
            log::debug!("{file} unchanged from the cache");
            return true;
        }

        let saved = cache.write(file, text).is_ok();
        self.post(post);
        saved
    }
}

/// The names of the options that lost their documentation, and of those that are missing.
fn split_skipped(skipped: &[Skipped]) -> (String, String) {
    let (undocumented, dropped): (Vec<&Skipped>, Vec<&Skipped>) = skipped
        .iter()
        .partition(|entry| matches!(entry, Skipped::Reduced(_)));

    let names = |entries: Vec<&Skipped>| {
        let names: Vec<&str> = entries.into_iter().map(Skipped::name).collect();
        names.join(", ")
    };

    (names(undocumented), names(dropped))
}

#[cfg(test)]
mod tests;
