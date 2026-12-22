use std::ffi::OsStr;
use std::path::Path;

use drakeflake_exec::LONG_TIMEOUT;

use super::UpdatePlan;
use crate::command::{failure, run_nix_raw};
use crate::error::FlakeError;
use crate::flake_target::Target;
use crate::nix::Nix;
use crate::pool::with_eval_slot;

/// Writes the lock an update would give to `file`. The one of the flake stays as it is.
pub fn lock_into(
    nix: &Nix,
    target: &Target,
    plan: &UpdatePlan,
    file: &Path,
) -> Result<(), FlakeError> {
    let args = plan
        .args()
        .map(OsStr::new)
        .chain([OsStr::new("--output-lock-file"), file.as_os_str()]);

    target.run_nix(nix, args, LONG_TIMEOUT).map(drop)
}

/// What building the system would do, in the words of Nix. `lock` takes the place of the lock of the flake.
pub fn dry_run(nix: &Nix, target: &Target, lock: Option<&Path>) -> Result<String, FlakeError> {
    let system = target.installable(".config.system.build.toplevel")?;
    let build = ["build", "--dry-run", "--no-link", "--no-write-lock-file"];

    let args = build
        .into_iter()
        .chain([system.as_str()])
        .map(OsStr::new)
        .chain(
            lock.into_iter()
                .flat_map(|file| [OsStr::new("--reference-lock-file"), file.as_os_str()]),
        );

    let answer = with_eval_slot(nix, || {
        run_nix_raw(
            nix,
            target.local_dir().as_deref(),
            args,
            LONG_TIMEOUT,
            log::Level::Warn,
        )
    })??;

    if answer.success() {
        Ok(answer.stderr().to_owned())
    } else {
        Err(failure(answer.stderr()))
    }
}

#[cfg(test)]
mod tests;
