use drakeflake_flake::{FlakeError, Nix, OptionSource, Target, UnitDefinition};

use crate::cache::{Cache, CacheUse};
use crate::keyed::cached_or;

pub fn unit_definitions_for(
    nix: &Nix,
    target: &Target,
    cache: &Cache,
    tree: &OptionSource,
    fingerprint: &str,
) -> Result<Vec<UnitDefinition>, FlakeError> {
    let file = match tree {
        OptionSource::System | OptionSource::Home => "units.json".to_owned(),
        OptionSource::HomeManager(user) => format!(
            "units-{}.json",
            drakeflake_fs::fnv1a_hex(user.as_str().as_bytes())
        ),
    };

    cached_or(cache, &file, Some(fingerprint), CacheUse::Reuse, || {
        drakeflake_flake::unit_definitions(nix, target, tree)
    })
}
