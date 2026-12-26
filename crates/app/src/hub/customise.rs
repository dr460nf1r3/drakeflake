//! Packages that are built in another way than nixpkgs builds them. Only the changes list stages them.

mod names;

use core::time::Duration;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_closure::{BUILD_LOGS, LastBuilds, StoreName};
use drakeflake_customise::{
    ArgumentInfo, FetchedSource, FoundPatch, OverlayUse, Package, PatchError, PresentSource,
    SourceError, Suggestion, TaggedVersion, TrialError, find_patch, read_patch, suggestions,
    test_file, verify,
};
use drakeflake_flake::{FlakeError, Rebuilds, Standing, SystemKind, Target, package_facts};
use drakeflake_pulls::Login;
use drakeflake_render::PackageAttr;
use drakeflake_state::{ArgumentName, Customisation, ManagedState};
pub(super) use names::{customised, recustomised};

use super::argv::{arg, echo};
use super::operations::{Exclusive, Operation, Outcome};
use super::preview::{is_this_machine, running};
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
    Patch(Reply<FoundPatch, PatchError>),
    Versions(Reply<Vec<TaggedVersion>, SourceError>),
    Source(Reply<FetchedSource, SourceError>),
    /// How long the last build of the package took on this machine.
    Took(PackageAttr, Duration),
    Standings(Standings),
}

/// What an update of nixpkgs did to the customised packages.
#[derive(Debug, Default)]
pub struct Standings {
    pub vanished: Vanished,
    /// The version of nixpkgs, where it is not older than the chosen one.
    pub caught_up: BTreeMap<PackageAttr, String>,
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

impl Standings {
    fn of(found: BTreeMap<PackageAttr, Option<Standing>>) -> Self {
        let mut standings = Self::default();

        for (attr, standing) in found {
            let Some(standing) = standing else {
                standings.vanished.insert(attr, None);
                continue;
            };

            if let Some(version) = standing.reached {
                standings.caught_up.insert(attr.clone(), version);
            }

            if !standing.missing.is_empty() {
                standings.vanished.insert(attr, Some(standing.missing));
            }
        }

        standings
    }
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
            let loaded = facts.map(|facts| Box::new(loaded(&job.hub, target, attr, facts)));

            if let Some(loaded) = &loaded {
                look_up_time(&job.hub, &loaded.package);
            }

            Ok(loaded)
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
            PatchOrigin::File(path) => read_patch(&path).map(FoundPatch::from),
            PatchOrigin::Address(typed) => {
                find_patch(job.nix.context(), &Login::anonymous(), &typed)
            }
        },
        |mail, reply| mail.customise.post(CustomiseMsg::Patch(reply)),
    )
}

pub fn find_versions(hub: &Arc<Hub>, present: PresentSource) -> Ticket {
    hub.ask(
        "customise-versions",
        move |job| {
            let pattern = present.pattern();
            drakeflake_customise::find_versions(job.nix.context(), &present.repo, pattern.as_ref())
        },
        |mail, reply| mail.customise.post(CustomiseMsg::Versions(reply)),
    )
}

/// `typed` is a tag or a commit.
pub fn fetch_source(hub: &Arc<Hub>, present: PresentSource, typed: String) -> Ticket {
    hub.ask_about_target(
        "customise-source",
        move |job, target| {
            let _activity = job
                .hub
                .console()
                .activity("customise", format!("Downloading {}…", present.repo));

            drakeflake_customise::fetch_source(&job.nix, target, &present, &typed)
        },
        |mail, reply| mail.customise.post(CustomiseMsg::Source(reply)),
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
/// It can also bring the version that was built by hand until now.
pub fn look_for_vanished(hub: &Arc<Hub>, state: &ManagedState) {
    if state.customised.is_empty() {
        hub.mail
            .customise
            .post(CustomiseMsg::Standings(Standings::default()));
        return;
    }

    let wanted = ManagedState {
        customised: state.customised.clone(),
        ..ManagedState::default()
    };

    hub.tell_about_target("customise-arguments", move |job, target| {
        match drakeflake_customise::standing(&job.nix, target, &wanted) {
            Ok(found) => job.post(|mail| {
                let standings = Standings::of(found);
                warn_of(&job.hub, &standings.vanished);
                mail.customise.post(CustomiseMsg::Standings(standings));
            }),
            Err(error) => {
                log::debug!("the arguments of the customised packages are not checked: {error}");
            }
        }
    });
}

/// The builds of the running system, so a package that always came from a cache has no time.
fn look_up_time(hub: &Arc<Hub>, package: &Package) {
    let attr = package.attr.clone();

    // A name of the store starts with a hash.
    let name = StoreName::of(&format!("x-{}", package.name));

    hub.tell_about_target("customise-time", move |job, target| {
        let took = is_this_machine(&job.nix, target)
            .then(|| running(&job.nix, target.kind))
            .flatten()
            .and_then(|closure| LastBuilds::of(&closure, Path::new(BUILD_LOGS)).took(&name));

        if let Some(took) = took {
            job.post(|mail| mail.customise.post(CustomiseMsg::Took(attr, took)));
        }
    });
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
    let mut package = Package::new(attr, facts);

    if target.kind == SystemKind::Home {
        package.overlay = OverlayUse::Home;
    }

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
