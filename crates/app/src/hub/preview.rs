//! What updating every input would bring, without changing the flake.

use std::path::Path;
use std::sync::Arc;

use drakeflake_closure::{BUILD_LOGS, Change, Closure, LastBuilds, Upcoming};
pub use drakeflake_evaluate::PreviewError;
use drakeflake_evaluate::{OtherLock, newest_plan, read_local_lock};
use drakeflake_flake::lock::{self, LockedInput};
use drakeflake_flake::{Nix, SystemKind, Target};

use super::{Hub, InputsMsg, PreviewNumber, generations, home_place};

#[derive(Debug)]
pub struct UpdatePreview {
    pub moved: Vec<Moved>,
    pub upcoming: Upcoming,
    /// Unknown for a host that is not this machine.
    pub changes: Option<Vec<Change>>,
    pub last_builds: LastBuilds,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Moved {
    pub input: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

pub fn start(hub: &Arc<Hub>, number: PreviewNumber) {
    hub.spawn_background("update-preview", move |hub, nix| {
        let _activity = hub
            .console()
            .activity("update-preview", "Previewing the update…");

        let result = hub
            .target()
            .ok_or(PreviewError::NotLocal)
            .and_then(|target| preview(nix, &target))
            .inspect_err(|error| log::warn!("no update preview: {error}"));

        hub.mail.inputs.post(InputsMsg::Preview(number, result));
    });
}

fn preview(nix: &Nix, target: &Target) -> Result<UpdatePreview, PreviewError> {
    let locked = read_local_lock(target)?;
    let newest = OtherLock::write(nix, target, &newest_plan(nix, &locked)?)?;
    let new_lock = newest.file();

    let moved = if new_lock.is_some() {
        let after = lock::read_lock(newest.folder()).map_err(PreviewError::Lock)?;

        moved_inputs(&locked, &after)
    } else {
        Vec::new()
    };

    let answer = lock::dry_run(nix, target, new_lock.as_deref()).map_err(PreviewError::Flake)?;
    let upcoming = Upcoming::parse(&answer);

    let running = is_this_machine(nix, target)
        .then(|| running(nix, target.kind))
        .flatten();

    Ok(UpdatePreview {
        moved,
        changes: running.as_ref().map(|running| upcoming.changes(running)),
        last_builds: running
            .map(|running| LastBuilds::of(&running, Path::new(BUILD_LOGS)))
            .unwrap_or_default(),
        upcoming,
    })
}

fn moved_inputs(before: &[LockedInput], after: &[LockedInput]) -> Vec<Moved> {
    after
        .iter()
        .filter_map(|new| {
            let old = before.iter().find(|old| old.name == new.name)?;

            (old.locked_url != new.locked_url || old.rev != new.rev).then(|| Moved {
                input: new.name.clone(),
                from: old.rev.clone(),
                to: new.rev.clone(),
            })
        })
        .collect()
}

pub fn is_this_machine(nix: &Nix, target: &Target) -> bool {
    if target.kind == SystemKind::Home {
        return home_place::is_mine(nix, target);
    }

    target.kind == SystemKind::native()
        && drakeflake_flake::local_hostname(nix.context()).as_deref() == Some(target.host.as_str())
}

fn running(nix: &Nix, kind: SystemKind) -> Option<Closure> {
    let roots: Vec<_> = generations::running(kind).into_iter().collect();

    drakeflake_closure::read(nix.context(), &roots, None)
        .inspect_err(|error| log::warn!("no old versions for the preview: {error}"))
        .ok()
}

#[cfg(test)]
mod tests;
