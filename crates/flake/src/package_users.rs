use drakeflake_exec::LONG_TIMEOUT;
use drakeflake_render::UserName;
use serde::{Deserialize, Serialize};

use crate::command::Query;
use crate::error::FlakeError;
use crate::expr::{PACKAGE_USERS, fill};
use crate::flake_target::Target;
use crate::nix::Nix;

/// A user that can have packages of their own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageUser {
    pub name: UserName,
    /// Through Home Manager.
    pub home: bool,
    /// Names of derivations without their version.
    pub packages: Vec<String>,
}

pub fn package_users(nix: &Nix, target: &Target) -> Result<Vec<PackageUser>, FlakeError> {
    target.eval_json(
        nix,
        &Query::new("packages of users", LONG_TIMEOUT).apply(&fill(PACKAGE_USERS, &[])?),
    )
}

#[cfg(test)]
mod tests;
