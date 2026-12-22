//! The cache rules shared by the app's load and the tray's background evaluation.

use crate::cache::{Cache, INSTALLED_FILE, OPTIONS_FILE, OPTIONS_KEY_FILE};

/// The option index only depends on the declarations, which its key covers.
#[must_use = "the answer decides whether the option index is built"]
pub fn options_reusable(cache: &Cache, index_key: Option<&str>) -> bool {
    index_key.is_some()
        && cache.read(OPTIONS_KEY_FILE).as_deref() == index_key
        && cache.read(OPTIONS_FILE).is_some()
}

/// The old key goes first, so a crash never leaves it beside a newer index.
#[must_use = "an index that was not stored must not count as saved"]
pub fn store_option_index(cache: &Cache, text: &str, index_key: Option<&str>) -> bool {
    cache.remove(OPTIONS_KEY_FILE).is_ok()
        && cache.write(OPTIONS_FILE, text).is_ok()
        && index_key.is_none_or(|key| cache.write(OPTIONS_KEY_FILE, key).is_ok())
}

#[must_use = "a list that was not stored must not count as saved"]
pub fn store_installed<T>(cache: &Cache, names: &[T]) -> bool
where
    T: ToString,
{
    let names: Vec<String> = names.iter().map(ToString::to_string).collect();

    cache.write_list(INSTALLED_FILE, &names).is_ok()
}

#[cfg(test)]
mod tests;
