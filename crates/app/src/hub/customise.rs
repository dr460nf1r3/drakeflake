//! Packages that are built in another way than nixpkgs builds them. Only the changes list stages them.

mod names;

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_customise::{
    ArgumentInfo, Package, PatchError, Suggestion, TrialError, download_patch, read_patch,
    suggestions, test_file, vanished_arguments, verify,
};
use drakeflake_flake::{FlakeError, Rebuilds, Target, package_facts};
use drakeflake_render::PackageAttr;
use drakeflake_state::{ArgumentName, Customisation, ManagedState, Patch};
pub(super) use names::{customised, recustomised};

use super::argv::{arg, echo};
use super::operations::{Exclusive, Operation, Outcome};
use super::{Hub, HubError, Reply, Ticket};

/// The arguments each package lost. `None` for a package that is gone.
pub type Vanished = BTreeMap<PackageAttr, Option<Vec<String>>>;

#[derive(Debug)]
pub enum CustomiseMsg {
    Reset,
    /// Without a package when nixpkgs has none of that name.
    Loaded(Reply<Option<Box<Loaded>>, FlakeError>),
    /// With what an overlay changes.
    Verified(Reply<Option<Rebuilds>, TrialError>),
    Patch(Reply<Patch, PatchError>),
    Vanished(Vanished),
}

#[derive(Debug)]
pub struct Loaded {
    pub package: Package,
    pub suggestions: BTreeMap<ArgumentName, Vec<Suggestion>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchOrigin {
    File(PathBuf),
    Address(String),
}

impl Exclusive {
    fn test_customised(
        &self,
        target: &Target,
        attr: &PackageAttr,
        custom: &Customisation,
    ) -> Outcome {
        let (file, link) = match write_test(target, attr, custom) {
            Ok(paths) => paths,
            Err(error) => {
                self.console().error(error);
                return Outcome::Failed;
            }
        };

        let Some(cwd) = target.local_dir().or_else(|| self.work_dir()) else {
            return Outcome::Failed;
        };

        let args = build_args(file, link);

        self.console().log(format!(
            "Building the customised {attr} on this machine, because no cache has it. This can take hours for a large package."
        ));
        self.console().log(echo(OsStr::new("nix"), &args));
        self.stream_pty(OsStr::new("nix"), &args, &cwd)
    }
}

pub fn load(hub: &Arc<Hub>, attr: PackageAttr) -> Ticket {
    hub.ask_about_target(
        "customise-load",
        move |job, target| {
            let _activity = job
                .hub
                .console()
                .activity("customise", format!("Reading the arguments of {attr}…"));

            let facts = package_facts(&job.nix, target, &attr)?;
            Ok(facts.map(|facts| Box::new(loaded(&job.hub, target, attr, facts))))
        },
        |mail, reply| mail.customise.post(CustomiseMsg::Loaded(reply)),
    )
}

pub fn check(hub: &Arc<Hub>, attr: PackageAttr, custom: Customisation) -> Ticket {
    hub.ask_about_target(
        "customise-check",
        move |job, target| {
            let _activity = job
                .hub
                .console()
                .activity("customise", format!("Checking the customised {attr}…"));

            verify(&job.nix, target, &attr, &custom)
        },
        |mail, reply| mail.customise.post(CustomiseMsg::Verified(reply)),
    )
}

pub fn fetch_patch(hub: &Arc<Hub>, origin: PatchOrigin) -> Ticket {
    hub.ask(
        "customise-patch",
        move |job| match origin {
            PatchOrigin::File(path) => read_patch(&path),
            PatchOrigin::Address(url) => download_patch(job.nix.context(), &url),
        },
        |mail, reply| mail.customise.post(CustomiseMsg::Patch(reply)),
    )
}

pub fn test_build(
    hub: &Arc<Hub>,
    attr: PackageAttr,
    custom: Customisation,
) -> Result<(), HubError> {
    let target = hub.target().ok_or(HubError::NoTarget)?;

    hub.spawn_exclusive(Operation::Customise, move |run| {
        run.test_customised(&target, &attr, &custom)
    })
}

/// An update of the inputs can take away an argument, and Nix only says so at the next rebuild.
pub fn look_for_vanished(hub: &Arc<Hub>, state: &ManagedState) {
    if state.customised.is_empty() {
        hub.mail
            .customise
            .post(CustomiseMsg::Vanished(Vanished::new()));
        return;
    }

    let wanted = ManagedState {
        customised: state.customised.clone(),
        ..ManagedState::default()
    };

    hub.tell_about_target(
        "customise-arguments",
        move |job, target| match vanished_arguments(&job.nix, target, &wanted) {
            Ok(vanished) => job.post(|mail| {
                warn_of(&job.hub, &vanished);
                mail.customise.post(CustomiseMsg::Vanished(vanished));
            }),
            Err(error) => {
                log::debug!("the arguments of the customised packages are not checked: {error}");
            }
        },
    );
}

fn warn_of(hub: &Hub, vanished: &Vanished) {
    for (attr, names) in vanished {
        hub.log_warn(names.as_ref().map_or_else(
            || format!("The customised package {attr} is gone from nixpkgs."),
            |names| {
                format!(
                    "{attr} no longer has the arguments {}. Change or remove its customisation.",
                    names.join(", ")
                )
            },
        ));
    }
}

fn loaded(
    hub: &Hub,
    target: &Target,
    attr: PackageAttr,
    facts: drakeflake_flake::PackageFacts,
) -> Loaded {
    let package = Package::new(attr, facts);
    let index = hub
        .caches()
        .for_target(target)
        .packages()
        .unwrap_or_default();

    let suggest = |argument: &ArgumentInfo| {
        argument
            .attr
            .is_some()
            .then(|| (argument.name.clone(), suggestions(argument, &index)))
    };

    Loaded {
        suggestions: package.arguments.iter().filter_map(suggest).collect(),
        package,
    }
}

/// The file that builds the package, and the link that keeps the result.
fn write_test(
    target: &Target,
    attr: &PackageAttr,
    custom: &Customisation,
) -> Result<(PathBuf, PathBuf), String> {
    let text = test_file(target, attr, custom).map_err(|error| error.to_string())?;
    let dir = drakeflake_fs::cache_dir()
        .map_err(|error| error.to_string())?
        .join("customise");

    let file = dir.join("test.nix");

    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&file, text))
        .map_err(|error| format!("Cannot write {}: {error}", file.display()))?;

    Ok((file, dir.join("result")))
}

fn build_args(file: PathBuf, link: PathBuf) -> Vec<OsString> {
    let options = drakeflake_flake::NIX_FEATURES.iter().map(arg);

    options
        .chain([
            arg("build"),
            // `getFlake` reads a flake that is not locked by its address.
            arg("--impure"),
            arg("--file"),
            file.into(),
            arg("--out-link"),
            link.into(),
            arg("-L"),
        ])
        .collect()
}

#[cfg(test)]
mod tests;
