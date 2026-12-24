//! What this machine runs, for the Installed page.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_closure::{BUILD_LOGS, Builds, ByHand, Closure, ClosureError, by_hand, removal};
use drakeflake_flake::{BuildCause, NIX_FEATURES, Nix, build_causes};

use super::operations::Reporting;
use super::preview::is_this_machine;
use super::{Hub, HubError};

const CLOSURE_FILE: &str = "closure.json";
const PROFILE: &str = ".nix-profile";

#[derive(Debug)]
pub enum InstalledMsg {
    Read(Vec<PathBuf>, Closure),
    /// The system is the one that was read before.
    Unchanged,
    Failed(ClosureError),
    ByHand(Vec<ByHand>),
    Builds(Builds),
    /// By derivation, only where the reason is certain.
    Causes(BTreeMap<String, BuildCause>),
}

/// `known` are the roots of what the page already shows.
pub fn load(hub: &Arc<Hub>, known: Vec<PathBuf>) {
    hub.spawn_background("installed", move |hub, nix| {
        let roots = drakeflake_closure::roots(std::env::home_dir().as_deref());

        let message = if roots == known && !roots.is_empty() {
            InstalledMsg::Unchanged
        } else {
            let _activity = hub
                .console()
                .activity("installed", "Reading what the system is made of…");

            let file = hub.caches().path().map(|root| root.join(CLOSURE_FILE));

            drakeflake_closure::read(nix.context(), &roots, file.as_deref()).map_or_else(
                |error| {
                    log::warn!("cannot read the running system: {error}");
                    InstalledMsg::Failed(error)
                },
                |closure| InstalledMsg::Read(roots, closure),
            )
        };

        hub.mail.installed.post(message);
    });
}

pub fn load_builds(hub: &Arc<Hub>, closure: Arc<Closure>) {
    hub.spawn_background("build-times", move |hub, nix| {
        let builds = Builds::of(&closure, Path::new(BUILD_LOGS));

        let names = builds
            .long
            .iter()
            .map(|build| (build.deriver.clone(), build.name.name.clone()))
            .collect();

        hub.mail.installed.post(InstalledMsg::Builds(builds));
        find_causes(hub, nix, &names);
    });
}

fn find_causes(hub: &Hub, nix: &Nix, names: &BTreeMap<String, String>) {
    let Some(target) = hub
        .target()
        .filter(|target| !names.is_empty() && is_this_machine(nix, target))
    else {
        return;
    };

    match build_causes(nix, &target, names) {
        Ok(causes) => hub.mail.installed.post(InstalledMsg::Causes(causes)),
        Err(error) => log::warn!("cannot tell why packages were built: {error}"),
    }
}

pub fn show_build_log(hub: &Arc<Hub>, path: &str) -> Result<(), HubError> {
    let command: Vec<OsString> = core::iter::once("nix")
        .chain(NIX_FEATURES)
        .chain(["log", "--", path])
        .map(OsString::from)
        .collect();

    hub.spawn_exclusive("build-log", Reporting::Shown, move |run| {
        run.in_work_dir(|dir| run.stream_command(&command, dir))
    })
}

pub fn load_by_hand(hub: &Arc<Hub>) {
    hub.spawn_background("by-hand", |hub, nix| {
        let found = by_hand(nix.context())
            .inspect_err(|error| log::warn!("cannot read the profile: {error}"))
            .unwrap_or_default();

        hub.mail.installed.post(InstalledMsg::ByHand(found));
    });
}

pub fn remove_by_hand(hub: &Arc<Hub>, package: ByHand) -> Result<(), HubError> {
    let profile = std::env::home_dir()
        .map(|home| home.join(PROFILE))
        .ok_or_else(|| HubError::invalid("There is no home folder."))?;

    hub.spawn_exclusive("by-hand", Reporting::Shown, move |run| {
        let command = removal(&profile, &package);
        let outcome = run.in_work_dir(|dir| run.stream_command(&command, dir));
        load_by_hand(run.hub());
        outcome
    })
}
