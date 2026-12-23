use drakeflake_flake::{DeclaredSecret, FlakeError, Nix, Persistence, Target};

use crate::cache::{Cache, PERSISTENCE_FILE, SECRETS_FILE};
use crate::keyed::cached_or;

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
    cached_or(cache, PERSISTENCE_FILE, fingerprint, || {
        drakeflake_flake::persistence(nix, target)
    })
}

pub fn secrets_current(
    nix: &Nix,
    target: &Target,
    cache: &Cache,
) -> Result<Vec<DeclaredSecret>, FlakeError> {
    let fingerprint = drakeflake_flake::fingerprint(nix, target)?;

    cached_or(cache, SECRETS_FILE, &fingerprint, || {
        drakeflake_flake::declared_secrets(nix, target)
    })
}
