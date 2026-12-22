use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use drakeflake_plan::{PARSER, Parser};

use crate::error::HelperError;

/// pkexec resets `PATH`. NixOS tools live here, and a bare program name is searched in the child's `PATH`.
pub const SYSTEM_PATH: &str = "/run/current-system/sw/bin:/nix/var/nix/profiles/default/bin";

pub fn resolve(path: &Path) -> Result<PathBuf, HelperError> {
    path.canonicalize().map_err(|source| HelperError::Resolve {
        path: path.to_path_buf(),
        source,
    })
}

/// The parser runs as root, so it is looked up in the system folders only and never in an inherited `PATH`.
pub fn system_parser() -> Result<Parser, HelperError> {
    find_program(SYSTEM_PATH.split(':').map(Path::new), PARSER)
        .map(Parser::At)
        .ok_or(HelperError::NoParser)
}

pub fn find_program<'a>(
    folders: impl IntoIterator<Item = &'a Path>,
    name: &str,
) -> Option<PathBuf> {
    folders
        .into_iter()
        .map(|folder| folder.join(name))
        .find(|path| {
            std::fs::metadata(path)
                .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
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
