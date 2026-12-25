//! Listing hosts and asking for the owner of a home evaluate the flake outputs, which copies the
//! flake into the store on every start. Both follow from `drakeflake_flake::hosts_key`.

use drakeflake_flake::{FlakeError, HomeOwner, Host, HostList};

use crate::cache::{Cache, CacheUse};
use crate::keyed;

const HOSTS_FILE: &str = "hosts.json";
const OWNER_FILE: &str = "home-owner.json";

/// `cache` belongs to the flake alone.
pub fn flake_hosts(
    cache: &Cache,
    key: Option<&str>,
    cache_use: CacheUse,
    evaluate: impl FnOnce() -> Result<HostList, FlakeError>,
) -> Result<Vec<Host>, FlakeError> {
    if let Some(hosts) = key
        .filter(|_| cache_use == CacheUse::Reuse)
        .and_then(|key| keyed::read(cache, HOSTS_FILE, key))
    {
        return Ok(hosts);
    }

    let HostList { hosts, complete } = evaluate()?;

    // The key would hide the missing homes until the flake changes.
    if let Some(key) = key.filter(|_| complete) {
        keyed::write(cache, HOSTS_FILE, key, &hosts);
    }

    Ok(hosts)
}

pub fn last(cache: &Cache) -> Option<Vec<Host>> {
    keyed::read_last(cache, HOSTS_FILE)
}

pub fn owner_of_home(
    cache: &Cache,
    key: Option<&str>,
    cache_use: CacheUse,
    evaluate: impl FnOnce() -> Result<HomeOwner, FlakeError>,
) -> Result<HomeOwner, FlakeError> {
    keyed::cached_or(cache, OWNER_FILE, key, cache_use, evaluate)
}

#[cfg(test)]
mod tests;
