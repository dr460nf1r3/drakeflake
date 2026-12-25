//! What a cache knows about its target. A missing or unreadable file reads as not known.

use core::str::FromStr as _;
use std::collections::BTreeSet;
use std::{fs, io};

use drakeflake_flake::{Host, OptionSource, PackageUser};
use drakeflake_fs::fnv1a_hex;
use drakeflake_render::{PackageAttr, UserName};
use drakeflake_store::{OptionIndex, PackageIndex, ValueSnapshot};
use serde::de::DeserializeOwned;

use super::{
    Cache, HOME_USERS_FILE, INSTALLED_FILE, OPTIONS_FILE, PACKAGES_FILE, VALUES_FILE, before_file,
    remove_if_present, tree_file,
};
use crate::error::EvaluateError;
use crate::fresh::Fresh;

const OPTIONS_KEY_FILE: &str = "options-key";
const PACKAGE_USERS_FILE: &str = "package-users.json";

/// How storing an answer ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use = "an answer that was not saved must not count as current"]
pub struct Stored {
    pub changed: bool,
    pub saved: bool,
}

impl Cache {
    /// `whole` and the tree of every known Home Manager user.
    #[must_use = "only reads the cache"]
    pub fn trees(&self, whole: OptionSource) -> Vec<OptionSource> {
        let users = self.home_users().unwrap_or_default();

        core::iter::once(whole)
            .chain(users.into_iter().map(OptionSource::HomeManager))
            .collect()
    }

    #[must_use = "only reads the cache"]
    pub fn options(&self, tree: &OptionSource) -> Option<OptionIndex> {
        self.read_parsed(&tree_file(tree, OPTIONS_FILE), OptionIndex::from_str)
    }

    /// The option index only depends on the declarations, which its key covers.
    #[must_use = "the answer decides whether the option index is built"]
    pub fn options_current(&self, tree: &OptionSource, index_key: Option<&str>) -> bool {
        index_key.is_some()
            && self.read(&tree_file(tree, OPTIONS_KEY_FILE)).as_deref() == index_key
            && self.contains(&tree_file(tree, OPTIONS_FILE))
    }

    /// The old key goes first, so a crash never leaves it beside a newer index.
    pub fn store_options<T>(
        &self,
        tree: &OptionSource,
        index: &Fresh<T>,
        index_key: Option<&str>,
    ) -> Stored {
        let key_file = tree_file(tree, OPTIONS_KEY_FILE);
        let forgotten = self.remove(&key_file).is_ok();
        let Stored { changed, saved } = self.replace(&tree_file(tree, OPTIONS_FILE), index.text());

        Stored {
            changed,
            saved: forgotten
                && saved
                && index_key.is_none_or(|key| self.write(&key_file, key).is_ok()),
        }
    }

    /// The names of the options before the last update of the inputs, `None` without such an update.
    #[must_use = "only reads the cache"]
    pub fn names_before_update(&self, tree: &OptionSource) -> Option<BTreeSet<String>> {
        self.read_parsed(&before_file(&tree_file(tree, OPTIONS_FILE)), |text| {
            serde_json::from_str(text)
        })
    }

    #[must_use = "only reads the cache"]
    pub fn values(&self, tree: &OptionSource) -> Option<ValueSnapshot> {
        self.read_parsed(&tree_file(tree, VALUES_FILE), ValueSnapshot::from_str)
    }

    #[must_use = "values that were not saved must not count as current"]
    pub fn store_values<T>(&self, tree: &OptionSource, values: &Fresh<T>) -> bool {
        self.write(&tree_file(tree, VALUES_FILE), values.text())
            .is_ok()
    }

    #[must_use = "values that stayed must not count as current"]
    pub fn forget_values(&self, tree: &OptionSource) -> bool {
        self.remove(&tree_file(tree, VALUES_FILE)).is_ok()
    }

    #[must_use = "only reads the cache"]
    pub fn packages(&self) -> Option<PackageIndex> {
        self.read_parsed(PACKAGES_FILE, PackageIndex::from_str)
    }

    pub fn store_packages<T>(&self, index: &Fresh<T>) -> Stored {
        self.replace(PACKAGES_FILE, index.text())
    }

    #[must_use = "only reads the cache"]
    pub fn installed(&self) -> Vec<PackageAttr> {
        self.read_json(INSTALLED_FILE).unwrap_or_default()
    }

    #[must_use = "a list that was not saved must not count as current"]
    pub fn store_installed(&self, names: &[PackageAttr]) -> bool {
        self.write_list(INSTALLED_FILE, names).is_ok()
    }

    #[must_use = "only reads the cache"]
    pub fn package_users(&self) -> Option<Vec<PackageUser>> {
        self.read_json(PACKAGE_USERS_FILE)
    }

    #[must_use = "a list that was not saved must not count as current"]
    pub fn store_package_users(&self, users: &[PackageUser]) -> bool {
        self.write_list(PACKAGE_USERS_FILE, users).is_ok()
    }

    /// `None` when nobody asked since the flake changed.
    #[must_use = "only reads the cache"]
    pub fn home_users(&self) -> Option<Vec<UserName>> {
        self.read_json(HOME_USERS_FILE)
    }

    /// An older list never stays behind when the new one cannot be written.
    #[must_use = "a list that was not saved must not count as current"]
    pub fn store_home_users(&self, users: &[UserName]) -> bool {
        self.forget_home_users() && self.write_list(HOME_USERS_FILE, users).is_ok()
    }

    #[must_use = "a list that stayed must not count as current"]
    pub fn forget_home_users(&self) -> bool {
        self.remove(HOME_USERS_FILE).is_ok()
    }

    /// The hosts of the last complete list, whose flake may have changed since.
    /// Only the cache of a flake has them.
    #[must_use = "only reads the cache"]
    pub fn last_hosts(&self) -> Option<Vec<Host>> {
        crate::hosts::last(self)
    }

    /// The attributes that hold more packages, as they were in the flake of `fingerprint`.
    #[must_use = "only reads the cache"]
    pub fn package_sets(&self, fingerprint: &str) -> Option<Vec<String>> {
        self.read_json(&format!("package-sets-{}.json", version(fingerprint)))
    }

    /// Removes what is known about the sets of every other flake.
    pub fn store_package_sets(&self, fingerprint: &str, sets: &[String]) {
        let version = version(fingerprint);

        // A lost list is evaluated again, and a stale file is never read.
        self.write_list(&format!("package-sets-{version}.json"), sets)
            .ok();
        self.forget_other_sets(&version)
            .unwrap_or_else(|error| log::warn!("cannot remove stale package sets: {error}"));
    }

    /// The packages of `set`, from the cache or from `evaluate`.
    pub fn packages_of_set<E>(
        &self,
        fingerprint: Option<&str>,
        set: &str,
        evaluate: impl FnOnce() -> Result<String, E>,
    ) -> Result<PackageIndex, EvaluateError>
    where
        E: Into<EvaluateError>,
    {
        let file = fingerprint
            .map(|fingerprint| format!("{}{}.json", set_prefix(set), version(fingerprint)));

        let known = file
            .as_deref()
            .and_then(|file| self.read_parsed(file, PackageIndex::from_str));

        if let Some(index) = known {
            log::debug!("package set {set}: cached");
            return Ok(index);
        }

        log::debug!("package set {set}: not cached, indexing");
        let index: Fresh<PackageIndex> = evaluate()
            .map_err(Into::into)?
            .parse()
            .map_err(EvaluateError::Parse)?;

        if let Some(file) = file {
            match self.lock_for_write() {
                Ok(_lock) => _ = self.write(&file, index.text()),
                Err(error) => log::debug!("not caching: {error}"),
            }
        }

        Ok(index.into_parsed())
    }

    fn forget_other_sets(&self, version: &str) -> io::Result<()> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };

        for entry in fs::read_dir(dir)? {
            let entry = entry?;

            if set_version(&entry.file_name().to_string_lossy())
                .is_some_and(|found| found != version)
            {
                remove_if_present(&entry.path())?;
            }
        }

        Ok(())
    }

    fn read_json<T>(&self, name: &str) -> Option<T>
    where
        T: DeserializeOwned,
    {
        self.read_parsed(name, |text| serde_json::from_str(text))
    }

    fn replace(&self, name: &str, text: &str) -> Stored {
        if self.read(name).as_deref() == Some(text) {
            log::debug!("{name} unchanged from the cache");

            return Stored {
                changed: false,
                saved: true,
            };
        }

        log::debug!("storing {name} ({} KiB)", text.len() / 1024);

        Stored {
            changed: true,
            saved: self.write(name, text).is_ok(),
        }
    }
}

/// Files of package sets are named after the flake they were read from.
fn version(fingerprint: &str) -> String {
    fnv1a_hex(fingerprint.as_bytes())
}

fn set_prefix(set: &str) -> String {
    format!("set-{}-", fnv1a_hex(set.as_bytes()))
}

fn set_version(name: &str) -> Option<&str> {
    let stem = name.strip_suffix(".json")?;

    stem.strip_prefix("package-sets-").or_else(|| {
        let (_, version) = stem.strip_prefix("set-")?.split_once('-')?;
        Some(version)
    })
}

#[cfg(test)]
mod tests;
