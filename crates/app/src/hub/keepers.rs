//! What keeps store paths alive, and the links that change it.

use core::time::Duration;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_closure::{ClosureError, Keepers, Places, Store};
use drakeflake_exec::{Context, Invocation};

use super::{GenerationsMsg, Hub, cleanup};

const PIN_TIMEOUT: Duration = Duration::from_mins(1);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkChange {
    /// Links of the app's own that keep these store paths.
    Pin(Vec<String>),
    Remove(Vec<PathBuf>),
}

/// `known` is the store as it was read before. Only a cleanup or a build changes it.
pub fn load(hub: &Arc<Hub>, known: Option<Arc<Store>>) {
    hub.spawn_background("keepers", move |hub, nix| {
        post(hub, nix.context(), known);
    });
}

pub fn change(hub: &Arc<Hub>, change: LinkChange, known: Arc<Store>) {
    hub.spawn_background("keepers", move |hub, nix| {
        match change {
            LinkChange::Pin(paths) => {
                if let Err(error) = pin(nix.context(), &pins_dir(), &paths) {
                    hub.log_error(format!("The store paths could not be kept: {error}"));
                }
            }
            LinkChange::Remove(links) => {
                for link in links {
                    if let Err(error) = remove(&link) {
                        hub.log_error(format!("Could not remove {}: {error}", link.display()));
                    }
                }
            }
        }

        post(hub, nix.context(), Some(known));
    });
}

fn post(hub: &Hub, exec: &Context, known: Option<Arc<Store>>) {
    let _activity = hub
        .console()
        .activity("keepers", "Reading what keeps the store in use…");

    let places = Places {
        tried: cleanup::tried_dir(),
        pins: pins_dir(),
    };

    let found = Keepers::read(exec, &places, known)
        .inspect_err(|error| log::warn!("cannot read what keeps the store in use: {error}"))
        .map(|keepers| (keepers, cleanup::reach(hub.capabilities().kind)));

    hub.mail.generations.post(GenerationsMsg::Keepers(found));
}

fn pins_dir() -> PathBuf {
    drakeflake_fs::state_dir()
        .inspect_err(|error| log::warn!("no folder for kept store paths: {error}"))
        .unwrap_or_default()
        .join("pins")
}

/// The links are named after the hash, which cannot look like `result`. nh removes those.
fn pin(exec: &Context, dir: &Path, paths: &[String]) -> Result<(), ClosureError> {
    let Some(hash) = paths
        .first()
        .and_then(|path| Path::new(path).file_name()?.to_str()?.split('-').next())
    else {
        return Ok(());
    };

    std::fs::create_dir_all(dir).map_err(ClosureError::Pin)?;
    let link = dir.join(hash);

    let args = ["--realise", "--add-root"]
        .iter()
        .map(OsStr::new)
        .chain([link.as_os_str()])
        .chain(paths.iter().map(OsStr::new));

    let answer = exec.run(Invocation::new("nix-store", args, PIN_TIMEOUT))?;

    if answer.success() {
        return Ok(());
    }

    let last = answer.stderr().trim().lines().next_back();
    Err(ClosureError::Nix(
        last.unwrap_or("nix-store failed").to_owned(),
    ))
}

/// Only a link into the store is removed, never what replaced it since the list was read.
fn remove(link: &Path) -> std::io::Result<()> {
    if link.read_link()?.starts_with("/nix/store") {
        std::fs::remove_file(link)
    } else {
        Err(std::io::Error::other("it no longer points into the store"))
    }
}

#[cfg(test)]
mod tests;
