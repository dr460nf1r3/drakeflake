use crate::error::FlakeError;
use crate::tree::OptionSource;

/// Bump on every expression change, so cached results of an older app version are not reused.
pub const EVAL_VERSION: u32 = 9;

pub const UNDOCUMENTED: &str = "(This option's documentation could not be evaluated.)";

pub const SIMPLIFY: &str = include_str!("expr/simplify.nix");

/// Every node's key is its full dotted path, so an uncatchable evaluation error names the broken option.
pub const WALK: &str = include_str!("expr/walk.nix");

pub const SHARD: &str = include_str!("expr/shard.nix");

pub const HOST_FILES: &str = include_str!("expr/host-files.nix");

pub const USER_FILES: &str = include_str!("expr/user-files.nix");

pub const SNAPSHOT: &str = include_str!("expr/snapshot.nix");

pub const RECHECK: &str = include_str!("expr/recheck.nix");

pub const SELECTED: &str = include_str!("expr/selected.nix");

/// `check` of `listOf`/`attrsOf` only tests the container, so element types are checked recursively.
pub const CHECK: &str = include_str!("expr/check.nix");

pub const VALUE: &str = include_str!("expr/value.nix");

pub const VALUES: &str = include_str!("expr/values.nix");

pub const DEFINITIONS: &str = include_str!("expr/definitions.nix");

pub const PACKAGES: &str = include_str!("expr/packages.nix");

pub const PACKAGE_SETS: &str = include_str!("expr/package-sets.nix");

pub const PACKAGE_SET: &str = include_str!("expr/package-set.nix");

pub const KNOWN_PACKAGES: &str = include_str!("expr/known-packages.nix");

pub const PACKAGE_META: &str = include_str!("expr/package-meta.nix");

pub const PACKAGE_POLICY: &str = include_str!("expr/package-policy.nix");

pub const PKGS_SOURCE: &str = include_str!("expr/pkgs-source.nix");

pub const PACKAGE_USERS: &str = include_str!("expr/package-users.nix");

pub const PACKAGE_LISTS: &str = include_str!("expr/package-lists.nix");

pub const BUILD_CAUSES: &str = include_str!("expr/build-causes.nix");

pub const CUSTOMISE: &str = include_str!("expr/customise.nix");

pub const CUSTOMISED: &str = include_str!("expr/customised.nix");

pub const CUSTOMISED_REBUILDS: &str = include_str!("expr/customised-rebuilds.nix");

pub const CUSTOMISED_STANDING: &str = include_str!("expr/customised-standing.nix");

pub const PINNED_VERSIONS: &str = include_str!("expr/pinned-versions.nix");

pub const HOME_MANAGER_USERS: &str = include_str!("expr/home-manager-users.nix");

pub const PERSISTENCE: &str = include_str!("expr/persistence.nix");

pub const IMAGE_FORMATS: &str = include_str!("expr/image-formats.nix");

pub const IMAGE: &str = include_str!("expr/image.nix");

pub const HARDWARE: &str = include_str!("expr/hardware.nix");

pub const CACHES: &str = include_str!("expr/caches.nix");

pub const MODULE_ARGS: &str = include_str!("expr/module-args.nix");

pub const INSTALLED: &str = include_str!("expr/installed.nix");

pub const OPTIONS_DOC: &str = include_str!("expr/options-doc.nix");

/// The part of an option tree that `Wanted` names.
pub const SELECTION: &str = include_str!("expr/selection.nix");

pub const ENTRIES: &str = include_str!("expr/entries.nix");

pub const DEV_SHELLS: &str = include_str!("expr/dev-shells.nix");

pub const OPTION_AT: &str = include_str!("expr/option-at.nix");

pub const SECRETS: &str = include_str!("expr/secrets.nix");

pub const STAGED: &str = include_str!("expr/staged.nix");

pub const UNITS: &str = include_str!("expr/units.nix");

pub const SET_OPTIONS: &str = include_str!("expr/set-options.nix");

pub const CHANGED: &str = include_str!("expr/changed.nix");

pub const UPGRADE: &str = include_str!("expr/upgrade.nix");

/// Forces the manual on over every module, so the option index ignores the user's docs settings.
pub const MANUAL: &str = include_str!("expr/manual.nix");

const NAME_OF: &str = include_str!("expr/name-of.nix");

const PLAIN: &str = include_str!("expr/plain.nix");

const NIXPKGS_PACKAGE: &str = include_str!("expr/nixpkgs-package.nix");

const PACKAGE_SOURCE: &str = include_str!("expr/package-source.nix");

/// Fragments are code shipped with the app and may hold placeholders themselves.
const FRAGMENTS: [(&str, &str); 9] = [
    ("__SIMPLIFY__", SIMPLIFY),
    ("__WALK__", WALK),
    ("__USER_FILES__", USER_FILES),
    ("__SHARD__", SHARD),
    ("__OPTION_AT__", OPTION_AT),
    ("__NAME_OF__", NAME_OF),
    ("__PLAIN__", PLAIN),
    ("__NIXPKGS_PACKAGE__", NIXPKGS_PACKAGE),
    ("__PACKAGE_SOURCE__", PACKAGE_SOURCE),
];

const MAX_NESTING: usize = 4;

/// Values are copied verbatim and never searched, so text in a flake path or user name stays text.
pub fn fill(template: &str, values: &[(&str, &str)]) -> Result<String, FlakeError> {
    let mut filled = String::with_capacity(template.len());
    fill_into(&mut filled, template, values, 0)?;
    Ok(filled)
}

/// Fills the option tree placeholders of the system configuration.
pub fn resolve(template: &str) -> Result<String, FlakeError> {
    OptionSource::System.specialise(template, &[])
}

fn fill_into(
    filled: &mut String,
    template: &str,
    values: &[(&str, &str)],
    depth: usize,
) -> Result<(), FlakeError> {
    let mut rest = template;

    while let Some((before, name, after)) = next_placeholder(rest) {
        filled.push_str(before);

        if let Some((_, fragment)) = FRAGMENTS.iter().find(|(key, _)| *key == name) {
            if depth >= MAX_NESTING {
                return Err(unfilled(name));
            }

            fill_into(filled, fragment, values, depth.saturating_add(1))?;
        } else if let Some((_, value)) = values.iter().find(|(key, _)| *key == name) {
            filled.push_str(value);
        } else {
            return Err(unfilled(name));
        }

        rest = after;
    }

    filled.push_str(rest);
    Ok(())
}

/// A placeholder is `__` and upper case letters or `_` up to the closing `__`.
fn next_placeholder(text: &str) -> Option<(&str, &str, &str)> {
    let mut search = 0;

    loop {
        let start = search + text.get(search..)?.find("__")?;
        let body = text.get(start + 2..)?;
        let length = body
            .find(|ch: char| !(ch.is_ascii_uppercase() || ch == '_'))
            .unwrap_or(body.len());

        let run = body.get(..length)?;

        if run.len() > 2
            && run.ends_with("__")
            && run.starts_with(|ch: char| ch.is_ascii_uppercase())
        {
            let end = start + 2 + length;
            return Some((text.get(..start)?, text.get(start..end)?, text.get(end..)?));
        }

        search = start + 2;
    }
}

fn unfilled(name: &str) -> FlakeError {
    debug_assert!(false, "the placeholder {name} has no value");
    FlakeError::UnfilledPlaceholder(name.to_owned())
}

#[cfg(test)]
mod tests;
