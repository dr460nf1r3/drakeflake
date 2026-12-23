//! What this machine runs, for the Installed page.

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_closure::{Closure, ClosureError};

use super::Hub;

const CLOSURE_FILE: &str = "closure.json";

#[derive(Debug)]
pub enum InstalledMsg {
    Read(Vec<PathBuf>, Closure),
    /// The system is the one that was read before.
    Unchanged,
    Failed(ClosureError),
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
