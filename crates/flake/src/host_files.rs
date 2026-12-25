use std::collections::BTreeMap;

use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::HostName;

use crate::command::{parse_json, run_nix};
use crate::error::FlakeError;
use crate::expr::HOST_FILES;
use crate::flake_target::{Target, validate_flake};
use crate::nix::Nix;

/// The files of the modules that each host of the flake imports.
///
/// `None` for a host that does not tell. The modules of Home Manager users are not among them.
pub type HostFiles = BTreeMap<HostName, Option<Vec<String>>>;

pub fn host_files(nix: &Nix, target: &Target) -> Result<HostFiles, FlakeError> {
    validate_flake(&target.flake)?;
    let hosts = format!("{}#{}", target.flake.trim(), target.kind.attr());

    let answer = run_nix(
        nix,
        target.local_dir().as_deref(),
        ["eval", "--json", hosts.as_str(), "--apply", HOST_FILES],
        LONG_TIMEOUT,
    )?;

    parse_json(&answer, "imported files")
}

#[cfg(test)]
mod tests;
