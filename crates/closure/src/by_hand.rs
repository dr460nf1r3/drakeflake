//! Packages in the profile of the user, which no configuration knows.

use core::time::Duration;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::Path;

use drakeflake_exec::{Context, Invocation};
use drakeflake_flake::NIX_FEATURES;
use serde::Deserialize;

use crate::error::ClosureError;
use crate::name::StoreName;
use crate::read::checked;

const TIMEOUT: Duration = Duration::from_secs(30);
/// Home Manager without NixOS installs its packages as one element.
const HOME_MANAGER: &str = "home-manager-path";
/// Only profiles of `nix-env` have it. `nix profile` would convert them, and `nix-env` could not use them afterwards.
const NIX_ENV_MANIFEST: &str = "manifest.nix";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByHand {
    /// How the profile calls it.
    pub element: String,
    pub path: String,
    pub name: StoreName,
    /// The attribute in nixpkgs, or a guess from the name.
    pub attr: String,
}

#[derive(Deserialize)]
struct Profile {
    elements: BTreeMap<String, Element>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Element {
    attr_path: Option<String>,
    #[serde(default)]
    store_paths: Vec<String>,
}

pub fn by_hand(exec: &Context) -> Result<Vec<ByHand>, ClosureError> {
    let args = NIX_FEATURES
        .iter()
        .chain(&["profile", "list", "--json"])
        .map(OsStr::new);

    let answer = checked(exec.run(Invocation::new("nix", args, TIMEOUT))?)?;
    let profile: Profile =
        serde_json::from_str(answer.stdout()).map_err(ClosureError::BadAnswer)?;

    Ok(profile
        .elements
        .into_iter()
        .filter(|(element, _)| element != HOME_MANAGER)
        .filter_map(|(element, found)| {
            let path = found.store_paths.into_iter().next()?;
            let name = StoreName::of(&path);

            Some(ByHand {
                attr: attribute(found.attr_path.as_deref(), &name),
                element,
                path,
                name,
            })
        })
        .collect())
}

/// `legacyPackages.x86_64-linux.python3Packages.black` without its first two parts. The `packages` of
/// another flake name nothing in nixpkgs, so the name has to do.
fn attribute(attr_path: Option<&str>, name: &StoreName) -> String {
    attr_path
        .and_then(|path| path.strip_prefix("legacyPackages."))
        .and_then(|path| path.split_once('.'))
        .map_or_else(|| name.name.clone(), |(_, attr)| attr.to_owned())
}

/// Removes it from `profile`, with the program that manages the profile.
pub fn removal(profile: &Path, package: &ByHand) -> Vec<OsString> {
    if profile.join(NIX_ENV_MANIFEST).exists() {
        return ["nix-env", "--uninstall", &package.path]
            .map(OsString::from)
            .to_vec();
    }

    core::iter::once("nix")
        .chain(NIX_FEATURES.iter().copied())
        .chain(["profile", "remove", "--", &package.element])
        .map(OsString::from)
        .collect()
}

#[cfg(test)]
mod tests;
