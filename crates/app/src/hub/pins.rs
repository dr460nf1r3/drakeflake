//! Packages from another nixpkgs and modules of nixos-hardware. Only the changes list stages what is found here.

mod names;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::{Nix, SystemKind, Target};
use drakeflake_hardware::Machine;
use drakeflake_pins::{
    Module, PinsError, fetch, fitting, modules, newest, suggested_packages, versions,
};
use drakeflake_pulls::{Github, Repo, Sources};
use drakeflake_render::PackageAttr;
use drakeflake_state::{Commit, ManagedState, ModulePath, Origin, Pin, PinnedPackage};
pub(super) use names::{moved, taken};

use super::job::Job;
use super::{ChangesMsg, Hub, LoginUse, PullsMsg, Reply, Ticket};

/// Holds the `sys` and `proc` the self-test shows instead of those of this machine.
const HARDWARE_ROOT: &str = "DRAKEFLAKE_HARDWARE_ROOT";

/// What the changes list stages for a source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pinned {
    Package(PackageAttr, PinnedPackage, Pin),
    Module(ModulePath, Pin),
    Update(Origin, Pin),
}

#[derive(Debug)]
pub enum PinsMsg {
    /// Another flake or host is loading.
    Reset,
    Found(Reply<Found, PinsError>),
    Checked(Reply<Checked, PinsError>),
    Updated(Reply<(Origin, Update), PinsError>),
    Hardware(Option<Hardware>),
    Modules(Reply<(Pin, Vec<Module>), PinsError>),
}

pub type Checked = Vec<(Origin, Result<Commit, PinsError>)>;

/// A package that can be staged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub attr: PackageAttr,
    pub from: Origin,
    pub pin: Pin,
    pub version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Update {
    Staged,
    Current,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hardware {
    pub machine: Machine,
    /// The flake has no module of nixos-hardware yet.
    pub wants_module: bool,
}

pub fn look_up(hub: &Arc<Hub>, attr: PackageAttr, from: Origin) -> Ticket {
    hub.ask_about_target(
        "pins-look-up",
        move |job, target| {
            let _activity = job
                .hub
                .console()
                .activity("pins", format!("Looking for {attr} in {}…", from.label()));

            find(job, target, attr, from)
        },
        |mail, reply| mail.pins.post(PinsMsg::Found(reply)),
    )
}

pub fn check(hub: &Arc<Hub>) -> Ticket {
    hub.ask_about_target(
        "pins-check",
        |job, _| {
            let _activity = job
                .hub
                .console()
                .activity("pins", "Checking the pinned sources for updates…");

            job.hub
                .staged_plan()
                .sources
                .keys()
                .filter(|origin| !matches!(origin, Origin::Revision(_)))
                .map(|origin| match newest(&job.nix, origin) {
                    Err(error) if error.is_cancelled() => Err(error),
                    commit => Ok((origin.clone(), commit)),
                })
                .collect()
        },
        |mail, reply| mail.pins.post(PinsMsg::Checked(reply)),
    )
}

pub fn update(hub: &Arc<Hub>, origin: Origin) -> Ticket {
    hub.ask_about_target(
        "pins-update",
        move |job, target| {
            let _activity = job
                .hub
                .console()
                .activity("pins", format!("Updating {}…", origin.label()));

            let Some(pin) = newer(job, target, &origin)? else {
                return Ok((origin, Update::Current));
            };

            let change = Pinned::Update(origin.clone(), pin);
            job.post(|mail| mail.changes.post(ChangesMsg::Pinned(change)));
            Ok((origin, Update::Staged))
        },
        |mail, reply| mail.pins.post(PinsMsg::Updated(reply)),
    )
}

pub fn look_at_hardware(hub: &Arc<Hub>) {
    hub.tell_about_target("pins-hardware", |job, target| {
        let found = hardware(job, target);
        job.post(|mail| mail.pins.post(PinsMsg::Hardware(found)));
    });
}

pub fn find_modules(hub: &Arc<Hub>, machine: Machine) -> Ticket {
    hub.ask_about_target(
        "pins-modules",
        move |job, target| {
            let _activity = job
                .hub
                .console()
                .activity("pins", "Reading the modules of nixos-hardware…");

            fitting_modules(&job.nix, target, &machine)
        },
        |mail, reply| mail.pins.post(PinsMsg::Modules(reply)),
    )
}

/// Without an answer of GitHub, the title alone names the packages.
pub fn suggest(hub: &Arc<Hub>, number: u32, title: String, login: LoginUse) {
    hub.spawn_persistent("pins-suggest", move |hub, nix| {
        let exec = nix.context();
        let login = login.login(exec);

        let files = Github::new(exec, &login)
            .changed_files(&Repo::nixpkgs(), number)
            .unwrap_or_else(|error| {
                log::debug!("no file list of nixpkgs #{number}: {error}");
                Vec::new()
            });

        hub.mail.pulls.post(PullsMsg::Suggested(
            number,
            suggested_packages(&files, &title),
        ));
    });
}

fn find(job: &Job, target: &Target, attr: PackageAttr, from: Origin) -> Result<Found, PinsError> {
    let nix = &job.nix;

    let pin = match job.hub.staged_plan().sources.get(&from) {
        Some(pin) => pin.clone(),
        None => fetch(nix, target, &from, newest(nix, &from)?)?.pin,
    };

    let version = versions(nix, target, &from, &pin, &[&attr])?
        .remove(&attr)
        .unwrap_or_default();

    Ok(Found {
        attr,
        from,
        pin,
        version,
    })
}

/// The newest commit, once everything taken from the source is known to be in it.
fn newer(job: &Job, target: &Target, origin: &Origin) -> Result<Option<Pin>, PinsError> {
    let nix = &job.nix;
    let plan = job.hub.staged_plan();
    let current = plan
        .sources
        .get(origin)
        .ok_or_else(|| PinsError::NoPin(origin.clone()))?;

    let rev = newest(nix, origin)?;

    if rev == current.rev {
        return Ok(None);
    }

    let fetched = fetch(nix, target, origin, rev)?;

    if *origin == Origin::Hardware {
        find_missing(&plan, &fetched.path)?;
    } else {
        let attrs: Vec<&PackageAttr> = plan
            .pinned
            .iter()
            .filter(|(_, package)| package.from == *origin)
            .map(|(attr, _)| attr)
            .collect();

        versions(nix, target, origin, &fetched.pin, &attrs)?;
    }

    Ok(Some(fetched.pin))
}

fn find_missing(plan: &ManagedState, source: &Path) -> Result<(), PinsError> {
    plan.modules
        .iter()
        .find(|path| !source.join(path.as_str()).exists())
        .map_or(Ok(()), |path| Err(PinsError::NoModule(path.clone())))
}

fn fitting_modules(
    nix: &Nix,
    target: &Target,
    machine: &Machine,
) -> Result<(Pin, Vec<Module>), PinsError> {
    let rev = newest(nix, &Origin::Hardware)?;
    let fetched = fetch(nix, target, &Origin::Hardware, rev)?;

    let known = std::fs::read_to_string(fetched.path.join("flake.nix"))
        .map(|text| modules(&text))
        .unwrap_or_default();

    if known.is_empty() {
        return Err(PinsError::NoModules);
    }

    Ok((
        fetched.pin,
        fitting(machine, &known).into_iter().cloned().collect(),
    ))
}

/// `None` unless the loaded NixOS system is the one of this machine.
fn hardware(job: &Job, target: &Target) -> Option<Hardware> {
    let replaced = std::env::var_os(HARDWARE_ROOT).map(PathBuf::from);

    if target.kind != SystemKind::NixOs || (replaced.is_none() && !is_this_host(target, &job.nix)) {
        return None;
    }

    let machine = Machine::read(replaced.as_deref().unwrap_or_else(|| Path::new("/")))?;

    Some(Hardware {
        machine,
        wants_module: job.hub.staged_plan().modules.is_empty() && !has_input(target),
    })
}

fn is_this_host(target: &Target, nix: &Nix) -> bool {
    drakeflake_flake::local_hostname(nix.context()).as_deref() == Some(target.host.as_str())
}

fn has_input(target: &Target) -> bool {
    drakeflake_flake::local_flake_dir(&target.flake)
        .and_then(|dir| drakeflake_flake::lock::read_lock(&dir).ok())
        .is_some_and(|inputs| {
            !Sources::new(&inputs, None)
                .of_repo(&Repo::nixos_hardware())
                .is_empty()
        })
}

#[cfg(test)]
mod tests;
