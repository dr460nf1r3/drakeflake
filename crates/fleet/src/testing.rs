//! Values the tests of several modules build alike.

use crate::checks::StorePath;
use crate::status::{NodeStatus, Reboot};

pub fn path(text: &str) -> StorePath {
    text.parse().unwrap()
}

/// A node that runs `current` as its boot default.
pub fn status(current: &str, state: &str, units: &[&str]) -> NodeStatus {
    NodeStatus {
        current: Some(path(current)),
        profile: Some(path(current)),
        reboot: Reboot::NotNeeded,
        kernel: None,
        uptime_seconds: None,
        state: Some(state.to_owned()),
        failed_units: units.iter().map(|unit| unit.parse().unwrap()).collect(),
        revision: None,
        nixpkgs_revision: None,
        nixos_version: None,
        deployed: None,
        root_free: None,
        nix_free: None,
    }
}
