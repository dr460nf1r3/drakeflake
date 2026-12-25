use drakeflake_evaluate::flake_hosts;
use drakeflake_flake::{FlakeError, Host, Nix, SystemKind};

use super::CacheUse;
use super::services::Services;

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
        .last_hosts()?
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

    flake_hosts(&cache, key.as_deref(), cache_use, || {
        let _activity = services
            .console
            .activity("target", "Reading hosts from the flake…");

        drakeflake_flake::list_hosts(nix, flake)
    })
}

#[cfg(test)]
mod tests;
