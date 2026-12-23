//! Caches what one expression returned until the flake changes.

use drakeflake_flake::FlakeError;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::cache::Cache;

#[derive(Deserialize)]
struct Stored<T> {
    fingerprint: String,
    value: T,
}

#[derive(Serialize)]
struct StoredRef<'a, T> {
    fingerprint: &'a str,
    value: &'a T,
}

pub fn cached_or<T>(
    cache: &Cache,
    file: &str,
    fingerprint: &str,
    evaluate: impl FnOnce() -> Result<T, FlakeError>,
) -> Result<T, FlakeError>
where
    T: Serialize + DeserializeOwned,
{
    let stored: Option<Stored<T>> = cache.read_parsed(file, |text| serde_json::from_str(text));

    if let Some(stored) = stored.filter(|stored| stored.fingerprint == fingerprint) {
        log::debug!("{file} is current");
        return Ok(stored.value);
    }

    let value = evaluate()?;

    // Without the file the next caller evaluates again.
    match serde_json::to_string(&StoredRef {
        fingerprint,
        value: &value,
    }) {
        Ok(text) => _ = cache.write(file, &text),
        Err(error) => log::warn!("cannot serialise cache file {file}: {error}"),
    }

    Ok(value)
}

#[cfg(test)]
mod tests;
