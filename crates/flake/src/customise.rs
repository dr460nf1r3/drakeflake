use std::collections::BTreeMap;

use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::{PackageAttr, render_string};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::command::{Query, json_arg};
use crate::error::FlakeError;
use crate::expr::{
    CUSTOMISE, CUSTOMISED, CUSTOMISED_REBUILDS, MISSING_ARGUMENTS, PKGS_SOURCE, fill,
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

/// Those of the `wanted` arguments that the packages no longer have. `None` for a package that is gone.
pub fn missing_arguments(
    nix: &Nix,
    target: &Target,
    wanted: &BTreeMap<&PackageAttr, Vec<&str>>,
) -> Result<BTreeMap<PackageAttr, Option<Vec<String>>>, FlakeError> {
    let apply = format!("({}) {}", fill(MISSING_ARGUMENTS, &[])?, json_arg(wanted)?);
    evaluate(nix, target, "arguments of customised packages", &apply)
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
