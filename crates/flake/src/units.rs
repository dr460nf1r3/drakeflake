use drakeflake_exec::LONG_TIMEOUT;
use serde::{Deserialize, Serialize};

use crate::command::Query;
use crate::error::FlakeError;
use crate::expr::UNITS;
use crate::flake_target::Target;
use crate::nix::Nix;
use crate::tree::OptionSource;

/// A file that sets something of a systemd unit.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct UnitDefinition {
    /// The suffix of the unit, or `modular` for one of `system.services`, whose units start with its name.
    pub kind: String,
    /// The mount point for a mount.
    pub name: String,
    /// Run by the systemd of a user.
    pub user: bool,
    /// As Nix sees it, so mostly in the store.
    pub file: String,
    /// Not a part of nixpkgs or Home Manager.
    pub own: bool,
}

pub fn unit_definitions(
    nix: &Nix,
    target: &Target,
    tree: &OptionSource,
) -> Result<Vec<UnitDefinition>, FlakeError> {
    let apply = tree.specialise(UNITS, &[])?;

    target.eval_json(nix, &Query::new("units", LONG_TIMEOUT).apply(&apply))
}
