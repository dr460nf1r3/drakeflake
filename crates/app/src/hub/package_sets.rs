use std::sync::Arc;

use drakeflake_evaluate::{Cache, EvalContext};
use drakeflake_flake::Skips;

use super::load::{Loader, log_step_failure};
use super::{Hub, PackagesMsg, Unanswered};

impl Loader<'_> {
    pub(super) fn keep_package_sets(
        &self,
        cache: &Cache,
        fingerprint: Option<&str>,
        sets: Vec<String>,
    ) {
        if let Some(fingerprint) = fingerprint {
            _ = self.save_to_cache(cache, || {
                cache.store_package_sets(fingerprint, &sets);
                true
            });
        }

        self.post(|mail| mail.packages.post(PackagesMsg::Sets(sets)));
    }

    pub(super) fn load_package_sets(&self, cache: &Cache, fingerprint: Option<&str>) {
        self.session
            .set_package_fingerprint(self.generation, fingerprint);

        if let Some(sets) = fingerprint.and_then(|fingerprint| cache.package_sets(fingerprint)) {
            log::debug!("package sets: {} cached", sets.len());
            self.post(|mail| mail.packages.post(PackagesMsg::Sets(sets)));
            return;
        }

        log::debug!("package sets: not cached, evaluating");
        let (nix, target) = (self.nix, self.target);

        match drakeflake_evaluate::package_sets(EvalContext { nix, target, cache }) {
            Ok(sets) => self.keep_package_sets(cache, fingerprint, sets),
            Err(error) if !self.is_current() || error.is_cancelled() => {
                log::debug!("package sets of a superseded load: {error}");
            }
            Err(error) => self
                .console
                .warn(format!("Could not list package sets: {error}")),
        }
    }

    fn index_set(&self, set: String) {
        let (nix, target) = (self.nix, self.target);

        let result = self.caches.for_target(target).packages_of_set(
            self.session.package_fingerprint().as_deref(),
            &set,
            || {
                let _activity = self
                    .console
                    .activity("package-set", format!("Indexing {set}…"));

                drakeflake_flake::package_set_index(
                    nix,
                    target,
                    &set,
                    &mut Skips::quiet(Vec::new()),
                )
            },
        );

        if !self.is_current() {
            log::debug!("package set {set}: system changed meanwhile, dropped");
            return;
        }

        if let Err(error) = &result {
            log_step_failure(&format!("package set {set}: indexing"), error);
        }

        let result = result.map(Arc::new).map_err(Unanswered::Failed);

        self.post(|mail| {
            mail.packages.post(PackagesMsg::SetIndex { set, result });
        });
    }
}

pub fn request_package_set(owner: &Arc<Hub>, set: String) {
    let generation = owner.session().generation();

    owner.spawn_background("package-set", move |hub, nix| {
        let Some(target) = hub.session().target() else {
            hub.session().post_if_current(generation, || {
                hub.mail().packages.post(PackagesMsg::SetIndex {
                    set,
                    result: Err(Unanswered::NoTarget),
                });
            });

            return;
        };

        Loader::new(hub.services(), nix, generation, &target).index_set(set);
    });
}

#[cfg(test)]
mod tests;
