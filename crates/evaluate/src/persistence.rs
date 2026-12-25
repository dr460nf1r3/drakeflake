use drakeflake_flake::{FlakeError, Nix, Persistence, Secrets, Target};

use crate::cache::{Cache, CacheUse};
use crate::keyed::cached_or;

const PERSISTENCE_FILE: &str = "persistence.json";
const SECRETS_FILE: &str = "secrets.json";

pub fn persistence_current(
    nix: &Nix,
    target: &Target,
    cache: &Cache,
) -> Result<Option<Persistence>, FlakeError> {
    let fingerprint = drakeflake_flake::fingerprint(nix, target)?;

    persistence_for(nix, target, cache, &fingerprint)
}

pub fn persistence_for(
    nix: &Nix,
    target: &Target,
    cache: &Cache,
    fingerprint: &str,
) -> Result<Option<Persistence>, FlakeError> {
    cached_or(
        cache,
        PERSISTENCE_FILE,
        Some(fingerprint),
        CacheUse::Reuse,
        || drakeflake_flake::persistence(nix, target),
    )
}

pub fn secrets_current(nix: &Nix, target: &Target, cache: &Cache) -> Result<Secrets, FlakeError> {
    let fingerprint = drakeflake_flake::fingerprint(nix, target)?;

    cached_or(
        cache,
        SECRETS_FILE,
        Some(&fingerprint),
        CacheUse::Reuse,
        || drakeflake_flake::secrets(nix, target),
    )
}
