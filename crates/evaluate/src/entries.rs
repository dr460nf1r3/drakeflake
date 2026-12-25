use drakeflake_flake::{Entries, FlakeError, Nix, Target};
use drakeflake_render::OptionName;

use crate::cache::{Cache, CacheUse};
use crate::keyed::cached_or;

pub fn entries_current(
    nix: &Nix,
    target: &Target,
    cache: &Cache,
    parent: &OptionName,
) -> Result<Entries, FlakeError> {
    let fingerprint = drakeflake_flake::fingerprint(nix, target)?;
    let file = format!(
        "entries-{}.json",
        drakeflake_fs::fnv1a_hex(parent.as_str().as_bytes())
    );

    cached_or(cache, &file, Some(&fingerprint), CacheUse::Reuse, || {
        drakeflake_flake::entries(nix, target, parent)
    })
}
