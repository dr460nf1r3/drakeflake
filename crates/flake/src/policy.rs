//! Whether nixpkgs builds a package with the settings of a configuration, and who made them.

use std::collections::BTreeMap;

use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::PackageAttr;
use serde::Deserialize;

use crate::command::{Query, json_arg};
use crate::error::FlakeError;
use crate::expr::{PACKAGE_POLICY, PKGS_SOURCE, fill};
use crate::flake_target::Target;
use crate::nix::Nix;

/// Settings of `nixpkgs.config` only have an effect when all are false.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PkgsSource {
    /// Through `nixpkgs.pkgs`.
    pub given: bool,
    pub read_only: bool,
    pub special: bool,
}

/// The files with a definition of each setting.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DefinedIn {
    pub allow_unfree: Vec<String>,
    pub allow_unfree_predicate: Vec<String>,
    pub permitted_insecure_packages: Vec<String>,
    pub allow_insecure_predicate: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackagePolicy {
    pub source: PkgsSource,
    pub pkgs_files: Vec<String>,
    /// `allowUnfreePackages` exists, and the lists of several files are joined.
    pub list_merges: bool,
    /// A definition with a priority hides those without one.
    pub overridden: bool,
    pub defined_in: DefinedIn,
    /// `None` for an attribute that is no package.
    pub packages: BTreeMap<PackageAttr, Option<Verdict>>,
}

/// Each flag means that nixpkgs refuses the package for this reason.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Verdict {
    /// With the version.
    pub name: String,
    pub pname: String,
    pub unfree: bool,
    /// Further unfree packages it is made of.
    #[serde(default)]
    pub also: Vec<String>,
    pub insecure: bool,
    pub broken: bool,
    pub vulnerabilities: Vec<String>,
}

pub fn package_policy(
    nix: &Nix,
    target: &Target,
    attrs: &[PackageAttr],
) -> Result<PackagePolicy, FlakeError> {
    let apply = format!(
        "({}) {}",
        fill(PACKAGE_POLICY, &[("__PKGS_SOURCE__", PKGS_SOURCE)])?,
        json_arg(&attrs)?
    );

    target.eval_json(
        nix,
        &Query::new("package policy", LONG_TIMEOUT).apply(&apply),
    )
}

#[cfg(test)]
mod tests;
