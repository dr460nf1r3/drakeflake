//! The cache rules shared by the app's load and the tray's background evaluation.

use drakeflake_fs::fnv1a_hex;
use drakeflake_store::PackageAttr;

use crate::cache::{Cache, INSTALLED_FILE, OPTIONS_FILE, OPTIONS_KEY_FILE};

/// The option index only depends on the declarations, which its key covers.
#[must_use = "the answer decides whether the option index is built"]
pub fn options_reusable(cache: &Cache, index_key: Option<&str>) -> bool {
    index_key.is_some()
        && cache.read(OPTIONS_KEY_FILE).as_deref() == index_key
        && cache.contains(OPTIONS_FILE)
}

/// The old key goes first, so a crash never leaves it beside a newer index.
#[must_use = "an index that was not stored must not count as saved"]
pub fn store_option_index(cache: &Cache, text: &str, index_key: Option<&str>) -> bool {
    cache.remove(OPTIONS_KEY_FILE).is_ok()
        && cache.write(OPTIONS_FILE, text).is_ok()
        && index_key.is_none_or(|key| cache.write(OPTIONS_KEY_FILE, key).is_ok())
}

#[must_use = "a list that was not stored must not count as saved"]
pub fn store_installed(cache: &Cache, names: &[PackageAttr]) -> bool {
    cache.write_list(INSTALLED_FILE, names).is_ok()
}

/// Files of package sets are named after the flake they were read from.
#[must_use = "the version is only computed"]
pub fn package_version(fingerprint: &str) -> String {
    fnv1a_hex(fingerprint.as_bytes())
}

#[must_use = "the file is only named"]
pub fn package_sets_file(version: &str) -> String {
    format!("package-sets-{version}.json")
}

#[cfg(test)]
mod tests;
