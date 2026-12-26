//! What this computer is made of, next to what the loaded configuration says about it.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::{FlakeError, Nix, SystemKind, Target};
use drakeflake_hardware::{Configured, Facts};

use super::pins::PinsMsg;
use super::{Hub, Reply, Ticket, pins};

/// Holds the `sys`, `proc` and `dev` the self-test shows instead of those of this machine.
const ROOT: &str = "DRAKEFLAKE_HARDWARE_ROOT";

#[derive(Debug)]
pub enum HardwareMsg {
    /// Another flake or host is loading.
    Reset,
    /// `None` for a system that is not the one of this machine.
    Facts(Option<Box<Facts>>),
    Compared(Reply<Option<Configured>, FlakeError>),
}

/// The facts come first, since the evaluation takes a while.
pub fn look(hub: &Arc<Hub>) -> Ticket {
    hub.ask_about_target(
        "hardware",
        |job, target| {
            let root = root(target, &job.nix);

            let machine = root
                .as_deref()
                .and_then(|root| pins::hardware(job, target, root));

            let facts = root.map(|root| Box::new(Facts::read(&root)));
            let is_here = facts.is_some();

            job.post(|mail| {
                mail.pins.post(PinsMsg::Hardware(machine));
                mail.hardware.post(HardwareMsg::Facts(facts));
            });

            if !is_here {
                return Ok(None);
            }

            let cache = job.hub.caches().for_target(target);
            drakeflake_evaluate::hardware_current(&job.nix, target, &cache).map(Some)
        },
        |mail, reply| mail.hardware.post(HardwareMsg::Compared(reply)),
    )
}

/// `None` unless the loaded NixOS system is the one of this machine.
pub(super) fn root(target: &Target, nix: &Nix) -> Option<PathBuf> {
    if target.kind != SystemKind::NixOs {
        return None;
    }

    std::env::var_os(ROOT)
        .map(PathBuf::from)
        .or_else(|| is_this_host(target, nix).then(|| Path::new("/").to_path_buf()))
}

fn is_this_host(target: &Target, nix: &Nix) -> bool {
    drakeflake_flake::local_hostname(nix.context()).as_deref() == Some(target.host.as_str())
}

#[cfg(test)]
mod tests;
