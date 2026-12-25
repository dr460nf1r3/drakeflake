//! Listing hosts evaluates the flake outputs, which copies the flake into the store
//! and burns CPU on every start.

use drakeflake_evaluate::cache::HOSTS_FILE;
use drakeflake_flake::{FlakeError, Host, HostList, Nix, SystemKind};
use serde::{Deserialize, Serialize};

use super::CacheUse;
use super::services::Services;

#[derive(Deserialize)]
struct CachedHosts {
    key: String,
    hosts: Vec<Host>,
}

#[derive(Serialize)]
struct HostsToCache<'a> {
    key: &'a str,
    hosts: &'a [Host],
}

/// `name` in the list of the last load, whose sources may have changed since.
pub(super) fn last_known(
    services: Services<'_>,
    flake: &str,
    name: &str,
    kind: Option<SystemKind>,
) -> Option<Host> {
    services
        .caches
        .for_flake(flake)
        .read_parsed(HOSTS_FILE, |text| serde_json::from_str::<CachedHosts>(text))?
        .hosts
        .into_iter()
        .find(|host| host.name == name && kind.is_none_or(|kind| kind == host.kind))
}

pub(super) fn hosts_of(
    services: Services<'_>,
    nix: &Nix,
    flake: &str,
    cache_use: CacheUse,
) -> Result<Vec<Host>, FlakeError> {
    let generated = services.session.generated_paths_of(flake);
    let key = drakeflake_flake::hosts_key(nix.context(), flake, &generated);
    let cache = services.caches.for_flake(flake);

    if let Some(key) = key.as_deref()
        && cache_use == CacheUse::Reuse
        && let Some(cached) =
            cache.read_parsed(HOSTS_FILE, |text| serde_json::from_str::<CachedHosts>(text))
        && cached.key == key
    {
        log::debug!("{} hosts of {flake} from the cache", cached.hosts.len());
        return Ok(cached.hosts);
    }

    let HostList { hosts, complete } = {
        let _activity = services
            .console
            .activity("target", "Reading hosts from the flake…");

        drakeflake_flake::list_hosts(nix, flake)?
    };

    // The key would hide the missing homes until the flake changes.
    if let Some(key) = key.filter(|_| complete) {
        let cached = HostsToCache {
            key: &key,
            hosts: &hosts,
        };

        match serde_json::to_string(&cached) {
            Ok(text) => {
                cache.write(HOSTS_FILE, &text).ok();
            }
            Err(error) => log::warn!("cannot cache the hosts of {flake}: {error}"),
        }
    }

    Ok(hosts)
}

#[cfg(test)]
mod tests;
