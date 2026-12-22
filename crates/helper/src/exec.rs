use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::HelperError;

/// pkexec resets `PATH`. NixOS tools live here, and a bare program name is searched in the child's `PATH`.
const SYSTEM_PATH: &str = "/run/current-system/sw/bin:/nix/var/nix/profiles/default/bin";

pub fn resolve(path: &Path) -> Result<PathBuf, HelperError> {
    path.canonicalize().map_err(|source| HelperError::Resolve {
        path: path.to_path_buf(),
        source,
    })
}

fn run_command(command: &mut Command) -> Result<(), HelperError> {
    let name = command.get_program().to_string_lossy().into_owned();
    let status = command.status().map_err(|source| HelperError::Spawn {
        program: name.clone(),
        source,
    })?;

    if status.success() {
        Ok(())
    } else {
        Err(HelperError::Failed {
            program: name,
            status,
        })
    }
}

pub fn run(
    program: impl AsRef<OsStr>,
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
) -> Result<(), HelperError> {
    run_command(Command::new(program).env("PATH", SYSTEM_PATH).args(args))
}
