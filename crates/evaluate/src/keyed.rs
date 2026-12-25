//! Caches what one evaluation returned until the flake changes.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::cache::{Cache, CacheUse};

/// The aliases read the files of versions that named the fields after their content.
#[derive(Deserialize)]
struct Stored<T> {
    #[serde(alias = "key")]
    fingerprint: String,
    #[serde(
        alias = "hosts",
        alias = "nodes",
        alias = "owner",
        alias = "systems",
        alias = "verdicts"
    )]
    value: T,
}

#[derive(Serialize)]
struct StoredRef<'a, T: ?Sized> {
    fingerprint: &'a str,
    value: &'a T,
}

/// Without a fingerprint nothing is read or stored.
pub fn cached_or<T, E>(
    cache: &Cache,
    file: &str,
    fingerprint: Option<&str>,
    cache_use: CacheUse,
    evaluate: impl FnOnce() -> Result<T, E>,
) -> Result<T, E>
where
    T: Serialize + DeserializeOwned,
{
    if let Some(known) = fingerprint
        .filter(|_| cache_use == CacheUse::Reuse)
        .and_then(|fingerprint| read(cache, file, fingerprint))
    {
        return Ok(known);
    }

    let value = evaluate()?;

    if let Some(fingerprint) = fingerprint {
        write(cache, file, fingerprint, &value);
    }

    Ok(value)
}

pub fn read<T>(cache: &Cache, file: &str, fingerprint: &str) -> Option<T>
where
    T: DeserializeOwned,
{
    stored(cache, file)
        .filter(|stored| stored.fingerprint == fingerprint)
        .map(|stored| {
            log::debug!("{file} is current");
            stored.value
        })
}

/// Also when the flake changed since.
pub fn read_last<T>(cache: &Cache, file: &str) -> Option<T>
where
    T: DeserializeOwned,
{
    stored(cache, file).map(|stored| stored.value)
}

/// Without the file the next caller evaluates again, so a failure is only logged.
pub fn write<T>(cache: &Cache, file: &str, fingerprint: &str, value: &T)
where
    T: Serialize + ?Sized,
{
    match serde_json::to_string(&StoredRef { fingerprint, value }) {
        Ok(text) => _ = cache.write(file, &text),
        Err(error) => log::warn!("cannot serialise cache file {file}: {error}"),
    }
}

fn stored<T>(cache: &Cache, file: &str) -> Option<Stored<T>>
where
    T: DeserializeOwned,
{
    cache.read_parsed(file, |text| serde_json::from_str(text))
}

#[cfg(test)]
mod tests;
