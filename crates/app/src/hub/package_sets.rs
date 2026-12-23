use std::sync::Arc;

use drakeflake_evaluate::cache::PACKAGES_SKIP_FILE;
use drakeflake_evaluate::{Cache, EvaluateError, package_sets_file, package_version};
use drakeflake_flake::Skips;
use drakeflake_fs::fnv1a_hex;
use drakeflake_store::PackageIndex;

use super::listing::readable;
use super::load::{Loader, log_step_failure};
use super::{Hub, PackagesMsg};

impl Loader<'_> {
    /// Names the file of this flake's sets and removes those of older ones.
    pub(super) fn start_package_sets(
        &self,
        cache: &Cache,
        fingerprint: Option<&str>,
    ) -> Option<String> {
        let version = fingerprint.map(package_version);
        self.session
            .set_package_version(self.generation, version.as_deref());

        if let Some(version) = &version {
            _ = self.save_to_cache(cache, || {
                remove_stale_sets(cache, version);
                true
            });
        }

        version.as_deref().map(package_sets_file)
    }

    pub(super) fn keep_package_sets(&self, cache: &Cache, file: Option<&str>, sets: Vec<String>) {
        if let Some(file) = file {
            _ = self.save_to_cache(cache, || cache.write_list(file, &sets).is_ok());
        }

        self.post(|mail| mail.packages.post(PackagesMsg::Sets(sets)));
    }

    pub(super) fn load_package_sets(&self, cache: &Cache, fingerprint: Option<&str>) {
        let file = self.start_package_sets(cache, fingerprint);

        let cached = file
            .as_ref()
            .and_then(|file| cache.read(file).map(|text| (file, text)))
            .and_then(|(file, text)| {
                serde_json::from_str::<Vec<String>>(&text)
                    .inspect_err(|err| log::warn!("ignoring the cached {file}: {err}"))
                    .ok()
            });

        if let Some(sets) = cached {
            log::debug!("package sets: {} cached", sets.len());
            self.post(|mail| mail.packages.post(PackagesMsg::Sets(sets)));
            return;
        }

        log::debug!("package sets: not cached, evaluating");
        match drakeflake_flake::package_sets(
            self.nix,
            self.target,
            &mut Skips::quiet(cache.read_list(PACKAGES_SKIP_FILE)),
        ) {
            Ok(sets) => self.keep_package_sets(cache, file.as_deref(), sets),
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

        let cache = self.caches.for_target(target);
        let file = self
            .session
            .package_version()
            .map(|version| format!("set-{}-{version}.json", fnv1a_hex(set.as_bytes())));

        let text = file.as_ref().and_then(|file| cache.read(file)).map_or_else(
            || {
                log::debug!("package set {set}: not cached, indexing");
                let result = {
                    let _activity = self
                        .console
                        .activity("package-set", format!("Indexing {set}…"));

                    drakeflake_flake::package_set_index(
                        nix,
                        target,
                        &set,
                        &mut Skips::quiet(Vec::new()),
                    )
                };

                if let (Ok(text), Some(file)) = (&result, &file) {
                    _ = self.save_to_cache(&cache, || cache.write(file, text).is_ok());
                }

                result
            },
            |text| {
                log::debug!("package set {set}: cached");
                Ok(text)
            },
        );

        if !self.is_current() {
            log::debug!("package set {set}: system changed meanwhile, dropped");
            return;
        }

        let result = text.map_err(EvaluateError::from).and_then(|text| {
            text.parse::<PackageIndex>()
                .map(Arc::new)
                .map_err(EvaluateError::Parse)
        });

        if let Err(error) = &result {
            log_step_failure(&format!("package set {set}: indexing"), error);
        }

        self.post(|mail| {
            mail.packages.post(PackagesMsg::SetIndex { set, result });
        });
    }
}

pub fn request_package_set(owner: &Arc<Hub>, set: String) {
    let generation = owner.session().generation();

    owner.spawn_background("package-set", move |hub, nix| {
        let Some(target) = hub.session().target() else {
            return;
        };

        Loader::new(hub.services(), nix, generation, &target).index_set(set);
    });
}

fn remove_stale_sets(cache: &Cache, version: &str) {
    let Some(dir) = cache.dir() else {
        return;
    };

    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) => {
            log::warn!("cannot list the cache {}: {err}", dir.display());
            return;
        }
    };

    let mut removed = 0_usize;

    for entry in readable(entries, dir) {
        if !is_stale_set_file(&entry.file_name().to_string_lossy(), version) {
            continue;
        }

        let path = entry.path();
        match std::fs::remove_file(&path) {
            Ok(()) => removed = removed.saturating_add(1),
            Err(err) => log::warn!("cannot remove the stale cache {}: {err}", path.display()),
        }
    }

    if removed > 0 {
        log::debug!("removed {removed} stale package set caches");
    }
}

fn is_stale_set_file(name: &str, version: &str) -> bool {
    let Some(stem) = name.strip_suffix(".json") else {
        return false;
    };

    let file_version = stem.strip_prefix("package-sets-").or_else(|| {
        let rest = stem.strip_prefix("set-")?;
        rest.split_once('-').map(|(_, set_version)| set_version)
    });

    file_version.is_some_and(|file_version| file_version != version)
}

#[cfg(test)]
mod tests;
