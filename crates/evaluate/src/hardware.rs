use drakeflake_flake::{FlakeError, Nix, Target};
use drakeflake_hardware::Configured;

use crate::cache::{Cache, CacheUse};
use crate::keyed::cached_or;

const HARDWARE_FILE: &str = "hardware.json";

pub fn hardware_current(
    nix: &Nix,
    target: &Target,
    cache: &Cache,
) -> Result<Configured, FlakeError> {
    let fingerprint = drakeflake_flake::fingerprint(nix, target)?;

    cached_or(
        cache,
        HARDWARE_FILE,
        Some(&fingerprint),
        CacheUse::Reuse,
        || drakeflake_flake::configured_hardware(nix, target),
    )
}
