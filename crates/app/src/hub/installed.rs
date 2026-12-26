//! What this machine runs, for the Installed page.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_closure::{BUILD_LOGS, Builds, ByHand, Closure, ClosureError, by_hand, removal};
use drakeflake_flake::{BuildCause, NIX_FEATURES, Nix, build_causes};

use super::operations::Operation;
use super::preview::is_this_machine;
use super::{DependenciesMsg, Hub, HubError, Reply, Ticket};

const CLOSURE_FILE: &str = "closure.json";
const PROFILE: &str = ".nix-profile";

/// With its roots.
type Running = (Vec<PathBuf>, Arc<Closure>);

#[derive(Debug)]
pub enum InstalledMsg {
    /// `None` when the system is the one that was read before.
    Read(Reply<Option<Running>, ClosureError>),
    ByHand(Vec<ByHand>),
    Builds(Builds),
    /// By derivation, only where the reason is certain.
    Causes(BTreeMap<String, BuildCause>),
}

/// `known` are the roots of what the page already shows.
pub fn load(hub: &Arc<Hub>, known: Vec<PathBuf>) -> Ticket {
    hub.ask(
        "installed",
        move |job| {
            let roots = drakeflake_closure::roots(std::env::home_dir().as_deref());

            if roots == known && !roots.is_empty() {
                return Ok(None);
            }

            let _activity = job
                .hub
                .console()
                .activity("installed", "Reading what the system is made of…");

            let file = job.hub.caches().path().map(|root| root.join(CLOSURE_FILE));

            let closure = drakeflake_closure::read(job.nix.context(), &roots, file.as_deref())?;
            let closure = Arc::new(closure);

            job.post(|mail| {
                let shared = Arc::clone(&closure);
                mail.dependencies.post(DependenciesMsg::Running(shared));
            });

            Ok(Some((roots, closure)))
        },
        |mail, reply| mail.installed.post(InstalledMsg::Read(reply)),
    )
}

pub fn load_builds(hub: &Arc<Hub>, closure: Arc<Closure>) {
    hub.spawn_persistent("build-times", move |hub, nix| {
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
        Err(error) => log::log!(
            error.log_level(),
            "cannot tell why packages were built: {error}"
        ),
    }
}

pub fn show_build_log(hub: &Arc<Hub>, path: &str) -> Result<(), HubError> {
    let command: Vec<OsString> = core::iter::once("nix")
        .chain(NIX_FEATURES)
        .chain(["log", "--", path])
        .map(OsString::from)
        .collect();

    hub.spawn_exclusive(Operation::BuildLog, move |run| {
        run.in_work_dir(|dir| run.stream_command(&command, dir))
    })
}

pub fn load_by_hand(hub: &Arc<Hub>) {
    hub.spawn_persistent("by-hand", |hub, nix| {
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

    hub.spawn_exclusive(Operation::ByHand, move |run| {
        let command = removal(&profile, &package);
        let outcome = run.in_work_dir(|dir| run.stream_command(&command, dir));
        load_by_hand(run.hub());
        outcome
    })
}

#[cfg(test)]
mod tests;
