use drakeflake_flake::{FlakeError, Nix, Target};
use drakeflake_render::PackageAttr;

use crate::cache::{APP_PACKAGES_FILE, Cache};
use crate::keyed::cached_or;

/// Those of `attrs` that are packages of the target.
pub fn known_packages_current(
    nix: &Nix,
    target: &Target,
    cache: &Cache,
    attrs: &[PackageAttr],
) -> Result<Vec<PackageAttr>, FlakeError> {
    let names: Vec<&str> = attrs.iter().map(PackageAttr::as_str).collect();

    let key = format!(
        "{}-{}",
        drakeflake_flake::fingerprint(nix, target)?,
        drakeflake_fs::fnv1a_hex(names.join(" ").as_bytes())
    );

    cached_or(cache, APP_PACKAGES_FILE, &key, || {
        drakeflake_flake::known_packages(nix, target, attrs)
    })
}
