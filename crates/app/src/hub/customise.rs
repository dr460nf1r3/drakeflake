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
use drakeflake_evaluate::cache::PACKAGES_FILE;
use drakeflake_exec::CancelToken;
use drakeflake_flake::{FlakeError, Nix, Rebuilds, Target, package_facts};
use drakeflake_plan::{ArgumentName, Customisation, ManagedState, Patch};
use drakeflake_render::PackageAttr;
use drakeflake_store::PackageIndex;
pub use names::{customised, recustomised};

use super::argv::{arg, echo};
use super::ids::{CustomiseNumber, TargetEpoch};
use super::operations::{Exclusive, Outcome, Reporting};
use super::{Hub, HubError};

/// The arguments each package lost. `None` for a package that is gone.
pub type Vanished = BTreeMap<PackageAttr, Option<Vec<String>>>;

#[derive(Debug)]
pub enum CustomiseMsg {
    Reset,
    Done(CustomiseNumber, Answer),
    Vanished(Vanished),
}

#[derive(Debug)]
pub enum Answer {
    Loaded(Result<Option<Box<Loaded>>, FlakeError>),
    /// With what an overlay changes.
    Verified(Result<Option<Rebuilds>, TrialError>),
    Patch(Result<Patch, PatchError>),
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

pub fn load(hub: &Arc<Hub>, number: CustomiseNumber, attr: PackageAttr) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("customise-load", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("customise", format!("Reading the arguments of {attr}…"));

        let Some(target) = hub.target() else {
            return;
        };

        let result = package_facts(nix, &target, &attr)
            .map(|facts| facts.map(|facts| Box::new(loaded(hub, &target, attr.clone(), facts))));

        answer(hub, epoch, number, Answer::Loaded(result));
    })
}

pub fn check(
    hub: &Arc<Hub>,
    number: CustomiseNumber,
    attr: PackageAttr,
    custom: Customisation,
) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("customise-check", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("customise", format!("Checking the customised {attr}…"));

        let Some(target) = hub.target() else {
            return;
        };

        let result = verify(nix, &target, &attr, &custom);
        answer(hub, epoch, number, Answer::Verified(result));
    })
}

pub fn fetch_patch(hub: &Arc<Hub>, number: CustomiseNumber, origin: PatchOrigin) -> CancelToken {
    let epoch = hub.session().target_epoch();

    hub.spawn_cancellable("customise-patch", move |hub, nix| {
        let patch = match origin {
            PatchOrigin::File(path) => read_patch(&path),
            PatchOrigin::Address(url) => download_patch(nix.context(), &url),
        };

        answer(hub, epoch, number, Answer::Patch(patch));
    })
}

fn answer(hub: &Hub, epoch: TargetEpoch, number: CustomiseNumber, answer: Answer) {
    hub.post_about_target(epoch, |mail| {
        mail.customise.post(CustomiseMsg::Done(number, answer));
    });
}

pub fn test_build(
    hub: &Arc<Hub>,
    attr: PackageAttr,
    custom: Customisation,
) -> Result<(), HubError> {
    let target = hub.target().ok_or(HubError::NoTarget)?;

    hub.spawn_exclusive("customise", Reporting::Shown, move |run| {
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

    let epoch = hub.session().target_epoch();

    hub.spawn_background("customise-arguments", move |hub, nix| {
        if let Some(vanished) = vanished(hub, nix, epoch, &wanted) {
            hub.post_about_target(epoch, |mail| {
                mail.customise.post(CustomiseMsg::Vanished(vanished));
            });
        }
    });
}

fn vanished(hub: &Hub, nix: &Nix, epoch: TargetEpoch, wanted: &ManagedState) -> Option<Vanished> {
    match vanished_arguments(nix, &hub.target()?, wanted) {
        Ok(_) if hub.session().target_epoch() != epoch => None,
        Ok(vanished) => {
            for (attr, names) in &vanished {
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

            Some(vanished)
        }
        Err(error) => {
            log::debug!("the arguments of the customised packages are not checked: {error}");
            None
        }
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
        .read_parsed(PACKAGES_FILE, str::parse::<PackageIndex>)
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
