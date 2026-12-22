use drakeflake_evaluate::cache::{FINGERPRINT_FILE, Refresh, VALUES_FILE};
use drakeflake_flake::{Nix, Target};

use super::super::CacheRoot;
use super::super::ids::LoadGeneration;
use super::super::load::Loader;
use super::super::services::Services;

/// Whether the reload merged into values that were current right before the write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Basis {
    Current,
    Stale,
}

pub(in crate::hub) fn flake_matches_cache(
    fresh: &str,
    cache_root: &CacheRoot,
    nix: &Nix,
    target: &Target,
) -> bool {
    let cache = cache_root.for_target(target);
    let cached =
        cache.read(FINGERPRINT_FILE).as_deref() == Some(fresh) && cache.contains(VALUES_FILE);

    cached && fingerprint_of(nix, target).is_some_and(|now| now == fresh)
}

/// The write left every value alone, so the data cached for `expected` holds for the new flake.
pub(in crate::hub) fn adopt_fingerprint(
    services: Services<'_>,
    generation: LoadGeneration,
    nix: &Nix,
    target: &Target,
    expected: &str,
) {
    let Some(fingerprint) = fingerprint_of(nix, target) else {
        return;
    };

    match services
        .caches
        .for_target(target)
        .adopt(expected, &fingerprint)
    {
        Ok(true) => _ = services.session.mark_fresh(generation, Some(&fingerprint)),
        Ok(false) => log::debug!("the cache changed meanwhile, its fingerprint is not adopted"),
        Err(error) => log::debug!("the fingerprint is not adopted: {error}"),
    }
}

pub(super) fn fingerprint_of(nix: &Nix, target: &Target) -> Option<String> {
    drakeflake_flake::fingerprint(nix, target)
        .inspect_err(|error| log::warn!("cannot fingerprint the configuration: {error}"))
        .ok()
}

/// Only a reload that merged into values current for the flake before the write may mark the
/// cache current, and only when no write happened while it ran.
pub(super) fn adopt_if_unchanged(
    loader: &Loader<'_>,
    refresh: Option<Refresh<'_>>,
    basis: Basis,
    before: Option<&str>,
) {
    if basis == Basis::Stale {
        log::debug!("the reload did not start from current data, its fingerprint is not adopted");
        return;
    }

    let after = fingerprint_of(loader.nix, loader.target);

    if before.is_none() || before != after.as_deref() {
        log::debug!("the configuration changed during the reload, its fingerprint is not adopted");
        return;
    }

    if !loader.commit(refresh, after.as_deref()) {
        log::debug!("a newer load or reload replaced this one, its fingerprint is not adopted");
    }
}
