//! The binary caches a host is configured with, and those of the Nix on this machine.

use drakeflake_exec::{LONG_TIMEOUT, SHORT_TIMEOUT};
use serde::Deserialize;

use crate::command::{Query, parse_json, run_nix};
use crate::error::FlakeError;
use crate::expr::{CACHES, fill};
use crate::flake_target::Target;
use crate::nix::Nix;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct HostCaches {
    /// Without `nix.enable`, for example with Determinate Nix on a Mac, no setting takes effect.
    pub enabled: bool,
    pub substituters: Vec<Placed>,
    pub keys: Vec<Placed>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Placed {
    pub value: String,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct LocalCaches {
    pub substituters: Listed,
    #[serde(rename = "trusted-public-keys")]
    pub keys: Listed,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Listed {
    pub value: Vec<String>,
}

pub fn host_caches(nix: &Nix, target: &Target) -> Result<HostCaches, FlakeError> {
    target.eval_json(
        nix,
        &Query::new("binary caches", LONG_TIMEOUT).apply(&fill(CACHES, &[])?),
    )
}

pub fn local_caches(nix: &Nix) -> Result<LocalCaches, FlakeError> {
    let answer = run_nix(nix, None, ["config", "show", "--json"], SHORT_TIMEOUT)?;
    parse_json(&answer, "Nix settings")
}

#[cfg(test)]
mod tests;
