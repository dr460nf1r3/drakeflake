//! The closures that the Dependencies page walks through, and the one question that it asks Nix.

use std::path::Path;
use std::sync::Arc;

use drakeflake_closure::{Closure, ClosureError, evidence};
use drakeflake_flake::{Nix, Target};

use super::{Hub, Reply, Ticket};

#[derive(Debug)]
pub enum DependenciesMsg {
    Running(Arc<Closure>),
    /// What **Check Impact** built. `None` when it is the running system or cannot be read.
    Staged(Option<Arc<Closure>>),
    Evidence(Reply<String, ClosureError>),
    /// Another flake or host, whose changes were not built.
    Reset,
}

/// Which file inside of `from` refers to `to`.
pub fn find_evidence(hub: &Arc<Hub>, from: String, to: String) -> Ticket {
    hub.ask(
        "evidence",
        move |job| {
            let dir = job.target.as_ref().and_then(Target::local_dir);
            evidence(job.nix.context(), dir.as_deref(), &from, &to)
        },
        |mail, reply| mail.dependencies.post(DependenciesMsg::Evidence(reply)),
    )
}

/// Has to run before the garbage collector can take the system away.
pub(super) fn read_staged(nix: &Nix, system: &Path) -> Option<Arc<Closure>> {
    drakeflake_closure::read(nix.context(), &[system.to_owned()], None)
        .inspect_err(|error| log::warn!("no dependencies of the new system: {error}"))
        .ok()
        .map(Arc::new)
}

#[cfg(test)]
mod tests;
