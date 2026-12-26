use std::collections::BTreeMap;

use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::{PackageAttr, render_string};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::command::{Query, json_arg};
use crate::error::FlakeError;
use crate::expr::{
    CUSTOMISE, CUSTOMISED, CUSTOMISED_REBUILDS, CUSTOMISED_STANDING, PKGS_SOURCE, fill,
};
use crate::flake_target::{Target, flake_ref};
use crate::nix::Nix;
use crate::policy::PkgsSource;
use crate::pool::with_eval_slot;

/// The package a customised expression starts from.
pub const CUSTOMISED_BASE: &str = "drakeflakeBase";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PackageFacts {
    pub arguments: BTreeMap<String, ArgumentFacts>,
    pub source: PkgsSource,
    /// Not part of a package set.
    pub top: bool,
    pub version: Option<String>,
    /// The files that hold the arguments.
    pub sources: BTreeMap<String, Option<String>>,
    pub unwrapped: Option<PackageAttr>,
    pub attributes: bool,
    pub tools: Option<Vec<Option<String>>>,
    pub configures: Option<bool>,
    pub tests: Option<bool>,
    #[serde(default)]
    pub upstream: UpstreamFacts,
}

/// What nixpkgs says about the source of a package.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct UpstreamFacts {
    /// Name and version, as the store path has them.
    pub name: Option<String>,
    pub owner: Option<String>,
    pub repo: Option<String>,
    /// The tag or the commit.
    pub at: Option<String>,
    /// `fetchFromGitHub` without any other argument gives the same source.
    pub plain: bool,
    /// Attributes with a second hash, which belongs to this version only.
    pub hashed: Vec<String>,
    pub patches: Option<Vec<Option<String>>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct ArgumentFacts {
    pub given: Given,
    /// File, line and column.
    pub at: Option<(String, usize, usize)>,
}

/// What nixpkgs passes. Empty when the package uses its default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Given {
    pub kind: Option<GivenKind>,
    pub name: Option<String>,
    pub version: Option<String>,
    pub value: Option<Value>,
    /// The attribute of `pkgs`, when it is not the one of the same name.
    pub attr: Option<PackageAttr>,
    /// Attributes of `pkgs` that hold the same kind of set.
    pub sets: Vec<PackageAttr>,
    /// Chosen for this package.
    pub own: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GivenKind {
    Package,
    Set,
    Bool,
    Int,
    String,
    Null,
    List,
    Function,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Rebuilds {
    pub packages: usize,
    pub rebuilt: usize,
}

/// What was customised about a package, as far as nixpkgs can catch up with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChosenPackage<'a> {
    pub arguments: Vec<&'a str>,
    pub version: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Standing {
    /// The arguments that the package no longer has.
    pub missing: Vec<String>,
    /// The version of nixpkgs, when it is not older than the chosen one.
    pub reached: Option<String>,
}

/// `None` when `attr` is no package. A value of nixpkgs that cannot be compared fails the evaluation,
/// so the second try leaves out which values nixpkgs chose for this package.
pub fn package_facts(
    nix: &Nix,
    target: &Target,
    attr: &PackageAttr,
) -> Result<Option<PackageFacts>, FlakeError> {
    let ask = |probe: bool| {
        let expression = fill(CUSTOMISE, &[("__PKGS_SOURCE__", PKGS_SOURCE)])?;
        let request = json_arg(&json!({"attr": attr, "probe": probe}))?;
        evaluate(
            nix,
            target,
            "package arguments",
            &format!("({expression}) {request}"),
        )
    };

    ask(true).or_else(|error| {
        if error.is_cancelled() || error.is_timeout() {
            return Err(error);
        }

        log::debug!("the arguments of {attr} are read without comparing them: {error}");
        ask(false)
    })
}

/// `package` is an expression over [`CUSTOMISED_BASE`], `pkgs`, `lib` and `config`. Nothing is built.
pub fn evaluate_customised(
    nix: &Nix,
    target: &Target,
    attr: &PackageAttr,
    package: &str,
) -> Result<(), FlakeError> {
    let function = customised(attr, package)?;
    let apply = format!(
        "sys: builtins.unsafeDiscardStringContext (({function}) {{ inherit (sys) config pkgs; }}).drvPath"
    );

    evaluate::<String>(nix, target, "customised package", &apply).map(drop)
}

/// How many of the installed packages an overlay with `package` changes.
pub fn customised_rebuilds(
    nix: &Nix,
    target: &Target,
    attr: &PackageAttr,
    package: &str,
) -> Result<Rebuilds, FlakeError> {
    let function = customised(attr, package)?;
    let name = render_string(attr.as_str());
    let apply = fill(
        CUSTOMISED_REBUILDS,
        &[("__ATTR__", &name), ("__CUSTOMISED__", &function)],
    )?;

    evaluate(nix, target, "packages an overlay changes", &apply)
}

/// The text of a file that `nix build --file` builds.
pub fn customised_file(
    target: &Target,
    attr: &PackageAttr,
    package: &str,
) -> Result<String, FlakeError> {
    target.config_ref()?;

    Ok(format!(
        "let sys = (builtins.getFlake {}).{}.{}; in\n({}) {{ inherit (sys) config pkgs; }}\n",
        render_string(&flake_ref(&target.flake)),
        target.kind.attr(),
        render_string(target.host.as_str()),
        customised(attr, package)?,
    ))
}

/// Downloads the source of the customised package, which fails when its hash is wrong.
pub fn fetch_customised(
    nix: &Nix,
    target: &Target,
    attr: &PackageAttr,
    package: &str,
) -> Result<(), FlakeError> {
    let source = format!("({}).src", customised_file(target, attr, package)?);

    // `getFlake` reads a flake that is not locked by its address.
    let args = ["build", "--impure", "--no-link", "--expr", &source];
    target.run_nix(nix, args, LONG_TIMEOUT).map(drop)
}

/// How the packages are doing in this nixpkgs. `None` for a package that is gone.
pub fn customised_standing(
    nix: &Nix,
    target: &Target,
    chosen: &BTreeMap<&PackageAttr, ChosenPackage<'_>>,
) -> Result<BTreeMap<PackageAttr, Option<Standing>>, FlakeError> {
    let apply = format!(
        "({}) {}",
        fill(CUSTOMISED_STANDING, &[])?,
        json_arg(chosen)?
    );

    evaluate(nix, target, "customised packages", &apply)
}

fn customised(attr: &PackageAttr, package: &str) -> Result<String, FlakeError> {
    let name = render_string(attr.as_str());
    fill(CUSTOMISED, &[("__ATTR__", &name), ("__PACKAGE__", package)])
}

fn evaluate<T>(nix: &Nix, target: &Target, what: &str, apply: &str) -> Result<T, FlakeError>
where
    T: serde::de::DeserializeOwned,
{
    with_eval_slot(nix, || {
        target.eval_json(nix, &Query::new(what, LONG_TIMEOUT).apply(apply))
    })?
}

#[cfg(test)]
mod tests;
