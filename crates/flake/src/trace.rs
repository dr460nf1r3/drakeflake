use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_explain::{Place, places};

use crate::error::FlakeError;
use crate::flake_target::Target;
use crate::nix::Nix;
use crate::pool::with_eval_slot;

/// Evaluates the system once more with the full trace, which Nix leaves out of a normal run.
/// `None` when it evaluates.
pub fn trace(nix: &Nix, target: &Target) -> Result<Option<Vec<Place>>, FlakeError> {
    let system = target.installable(&format!("{}.drvPath", target.kind.build_attr()))?;
    let args = [
        "eval",
        "--raw",
        "--show-trace",
        "--no-write-lock-file",
        &system,
    ];

    with_eval_slot(nix, || target.run_nix(nix, args, LONG_TIMEOUT))?.map_or_else(
        |error| {
            let found = error.output().map(places);
            found.map(Some).ok_or(error)
        },
        |_| Ok(None),
    )
}

#[cfg(test)]
mod tests;
