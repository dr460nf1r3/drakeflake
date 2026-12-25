use std::collections::BTreeMap;
use std::path::Path;

use drakeflake_exec::{LONG_TIMEOUT, SHORT_TIMEOUT};
use drakeflake_render::PackageAttr;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::command::{Query, json_arg};
use crate::error::FlakeError;
use crate::expr::{
    BUILD_CAUSES, INSTALLED, KNOWN_PACKAGES, PACKAGE_META, PACKAGE_SET, PACKAGE_SETS, PACKAGES,
    PINNED_VERSIONS, fill,
};
use crate::flake_target::Target;
use crate::nix::Nix;
use crate::pool::with_eval_slot;
use crate::shard::{Broken, EvalJob, Output, Skips, eval_merged};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packages {
    pub index: String,
    /// Attributes that hold more packages, such as `python3Packages`.
    pub sets: Vec<String>,
}

/// Why no binary cache had a package.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BuildCause {
    /// It is another derivation without the overlays of the configuration.
    Overlay,
    /// The public cache of NixOS has no unfree packages.
    Unfree,
}

pub fn package_index(
    nix: &Nix,
    target: &Target,
    skips: &mut Skips<'_>,
) -> Result<Packages, FlakeError> {
    let installable = target.config_ref()?;
    let mut packages = eval_merged(
        nix,
        flat_job(
            "packages",
            &installable,
            target.local_dir().as_deref(),
            &fill(PACKAGES, &[])?,
        ),
        skips,
    )?;

    let sets = set_names(&packages);
    packages.retain(|_, entry| entry.is_object());

    Ok(Packages {
        index: Value::Object(packages).to_string(),
        sets,
    })
}

pub fn package_sets(
    nix: &Nix,
    target: &Target,
    skips: &mut Skips<'_>,
) -> Result<Vec<String>, FlakeError> {
    let installable = target.config_ref()?;
    let what = "top-level attributes for package sets";
    let merged = eval_merged(
        nix,
        flat_job(
            what,
            &installable,
            target.local_dir().as_deref(),
            &fill(PACKAGE_SETS, &[])?,
        ),
        skips,
    )?;

    let sets = set_names(&merged);
    log::debug!("{} package sets", sets.len());
    Ok(sets)
}

fn set_names(merged: &Map<String, Value>) -> Vec<String> {
    let mut sets: Vec<String> = merged
        .iter()
        .filter(|(_, entry)| entry.as_bool() == Some(true))
        .map(|(name, _)| name.clone())
        .collect();

    sets.sort_unstable();
    sets
}

#[must_use = "only checks the name"]
fn is_package_set_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-'))
}

pub fn package_set_index(
    nix: &Nix,
    target: &Target,
    set: &str,
    skips: &mut Skips<'_>,
) -> Result<String, FlakeError> {
    if !is_package_set_name(set) {
        return Err(FlakeError::NotPackageSet(set.to_owned()));
    }

    let installable = target.config_ref()?;
    let template = fill(PACKAGE_SET, &[("__SET__", set)])?;
    let what = format!("packages in {set}");
    let packages = eval_merged(
        nix,
        flat_job(
            &what,
            &installable,
            target.local_dir().as_deref(),
            &template,
        ),
        skips,
    )?;

    Ok(Value::Object(packages).to_string())
}

const fn flat_job<'a>(
    what: &'a str,
    installable: &'a str,
    cwd: Option<&'a Path>,
    template: &'a str,
) -> EvalJob<'a> {
    EvalJob {
        what,
        installable,
        cwd,
        template,
        broken: Broken::Skip,
        output: Output::Flat,
        split: 1,
        lock: None,
    }
}

pub fn package_meta(nix: &Nix, target: &Target, attr: &PackageAttr) -> Result<Value, FlakeError> {
    let apply = format!("({PACKAGE_META}) {}", json_arg(&attr)?);

    target.eval_json(
        nix,
        &Query::new("package metadata", SHORT_TIMEOUT).apply(&apply),
    )
}

/// `wanted` maps derivations to package names. Only those the configuration still builds the same way are in the answer.
pub fn build_causes(
    nix: &Nix,
    target: &Target,
    wanted: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, BuildCause>, FlakeError> {
    let apply = format!("({BUILD_CAUSES}) {}", json_arg(wanted)?);

    with_eval_slot(nix, || {
        target.eval_json(
            nix,
            &Query::new("reasons for a build", LONG_TIMEOUT).apply(&apply),
        )
    })?
}

/// Those of `attrs` that are packages, for attributes no index lists.
pub fn known_packages(
    nix: &Nix,
    target: &Target,
    attrs: &[PackageAttr],
) -> Result<Vec<PackageAttr>, FlakeError> {
    let apply = format!("({KNOWN_PACKAGES}) {}", json_arg(&attrs)?);

    with_eval_slot(nix, || {
        target.eval_json(
            nix,
            &Query::new("packages of the app catalog", LONG_TIMEOUT).apply(&apply),
        )
    })?
}

/// The versions of `attrs` in the nixpkgs archive at `url`, built with the settings of the system.
/// `None` for a package that is not there or cannot be evaluated.
pub fn pinned_versions(
    nix: &Nix,
    target: &Target,
    (url, sha256): (&str, &str),
    attrs: &[&PackageAttr],
) -> Result<BTreeMap<PackageAttr, Option<String>>, FlakeError> {
    let args = json!({"url": url, "sha256": sha256, "attrs": attrs});
    let apply = format!("({PINNED_VERSIONS}) {}", json_arg(&args)?);

    target.eval_json(
        nix,
        &Query::new("package versions", LONG_TIMEOUT).apply(&apply),
    )
}

pub fn installed_packages(nix: &Nix, target: &Target) -> Result<Vec<PackageAttr>, FlakeError> {
    let installed: Vec<PackageAttr> = with_eval_slot(nix, || {
        target.eval_json(
            nix,
            &Query::new("package list", LONG_TIMEOUT).apply(&fill(INSTALLED, &[])?),
        )
    })??;

    log::debug!("{}: {} installed packages", target.host, installed.len());
    Ok(installed)
}

#[cfg(test)]
mod tests;
