//! Packages from another nixpkgs and modules of nixos-hardware. Only the changes list stages what is found here.

mod names;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_flake::{Nix, SystemKind, Target};
use drakeflake_pins::{
    Machine, Module, PinsError, fetch, fitting, modules, newest, suggested_packages, versions,
};
use drakeflake_pulls::{Github, Repo, Sources};
use drakeflake_render::PackageAttr;
use drakeflake_state::{Commit, ManagedState, ModulePath, Origin, Pin, PinnedPackage};
pub use names::{moved, taken};

use super::{ChangesMsg, Hub, LoginUse, PullsMsg};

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
    Found(Result<Found, PinsError>),
    Checked(Vec<(Origin, Result<Commit, PinsError>)>),
    Updated(Origin, Result<Update, PinsError>),
    Hardware(Option<Hardware>),
    Modules(Result<(Pin, Vec<Module>), PinsError>),
}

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

pub fn look_up(hub: &Arc<Hub>, attr: PackageAttr, from: Origin) -> CancelToken {
    hub.spawn_cancellable("pins-look-up", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("pins", format!("Looking for {attr} in {}…", from.label()));

        hub.mail
            .pins
            .post(PinsMsg::Found(find(hub, nix, attr, from)));
    })
}

pub fn check(hub: &Arc<Hub>) -> CancelToken {
    hub.spawn_cancellable("pins-check", |hub, nix| {
        let _activity = hub
            .console()
            .activity("pins", "Checking the pinned sources for updates…");

        let checked = hub
            .staged_plan()
            .sources
            .keys()
            .filter(|origin| !matches!(origin, Origin::Revision(_)))
            .map(|origin| (origin.clone(), newest(nix, origin)))
            .collect();

        hub.mail.pins.post(PinsMsg::Checked(checked));
    })
}

pub fn update(hub: &Arc<Hub>, origin: Origin) -> CancelToken {
    hub.spawn_cancellable("pins-update", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("pins", format!("Updating {}…", origin.label()));

        let result = newer(hub, nix, &origin).map(|pin| {
            pin.map_or(Update::Current, |pin| {
                hub.mail
                    .changes
                    .post(ChangesMsg::Pinned(Pinned::Update(origin.clone(), pin)));
                Update::Staged
            })
        });

        hub.mail.pins.post(PinsMsg::Updated(origin, result));
    })
}

pub fn look_at_hardware(hub: &Arc<Hub>) {
    hub.spawn_background("pins-hardware", |hub, nix| {
        hub.mail.pins.post(PinsMsg::Hardware(hardware(hub, nix)));
    });
}

pub fn find_modules(hub: &Arc<Hub>, machine: Machine) -> CancelToken {
    hub.spawn_cancellable("pins-modules", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("pins", "Reading the modules of nixos-hardware…");

        hub.mail
            .pins
            .post(PinsMsg::Modules(fitting_modules(hub, nix, &machine)));
    })
}

/// Without an answer of GitHub, the title alone names the packages.
pub fn suggest(hub: &Arc<Hub>, number: u32, title: String, login: LoginUse) {
    hub.spawn_background("pins-suggest", move |hub, nix| {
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

fn find(hub: &Hub, nix: &Nix, attr: PackageAttr, from: Origin) -> Result<Found, PinsError> {
    let target = hub.target().ok_or(PinsError::NoSystem)?;

    let pin = match hub.staged_plan().sources.get(&from) {
        Some(pin) => pin.clone(),
        None => fetch(nix, &target, &from, newest(nix, &from)?)?.pin,
    };

    let version = versions(nix, &target, &from, &pin, &[&attr])?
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
fn newer(hub: &Hub, nix: &Nix, origin: &Origin) -> Result<Option<Pin>, PinsError> {
    let target = hub.target().ok_or(PinsError::NoSystem)?;
    let plan = hub.staged_plan();
    let current = plan
        .sources
        .get(origin)
        .ok_or_else(|| PinsError::NoPin(origin.clone()))?;

    let rev = newest(nix, origin)?;

    if rev == current.rev {
        return Ok(None);
    }

    let fetched = fetch(nix, &target, origin, rev)?;

    if *origin == Origin::Hardware {
        find_missing(&plan, &fetched.path)?;
    } else {
        let attrs: Vec<&PackageAttr> = plan
            .pinned
            .iter()
            .filter(|(_, package)| package.from == *origin)
            .map(|(attr, _)| attr)
            .collect();

        versions(nix, &target, origin, &fetched.pin, &attrs)?;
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
    hub: &Hub,
    nix: &Nix,
    machine: &Machine,
) -> Result<(Pin, Vec<Module>), PinsError> {
    let target = hub.target().ok_or(PinsError::NoSystem)?;
    let rev = newest(nix, &Origin::Hardware)?;
    let fetched = fetch(nix, &target, &Origin::Hardware, rev)?;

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
fn hardware(hub: &Hub, nix: &Nix) -> Option<Hardware> {
    let target = hub.target()?;
    let replaced = std::env::var_os(HARDWARE_ROOT).map(PathBuf::from);

    if target.kind != SystemKind::NixOs || (replaced.is_none() && !is_this_host(&target, nix)) {
        return None;
    }

    let machine = Machine::read(replaced.as_deref().unwrap_or_else(|| Path::new("/")))?;

    Some(Hardware {
        machine,
        wants_module: hub.staged_plan().modules.is_empty() && !has_input(&target),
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
