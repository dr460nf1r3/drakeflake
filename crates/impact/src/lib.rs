//! What a switch from the running system to a built one would do to this machine.

mod firewall;
mod units;
mod users;

use std::path::Path;

use drakeflake_closure::{Difference, difference};
use drakeflake_exec::Context;
use drakeflake_fleet::{BuiltSystem, Finding, NodeRoom, StorePath, UnitChanges, findings};
pub use firewall::{FirewallChange, Port};

/// Units a graphical session runs in.
const DISPLAY: [&str; 2] = ["display-manager.service", "greetd.service"];

/// The folder with the link to the system that runs on this machine.
pub const RUN: &str = "/run";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Impact {
    /// The running system is the built one.
    pub same: bool,
    pub findings: Vec<Finding>,
    pub firewall: Option<FirewallChange>,
    pub removed_users: Vec<String>,
    /// An estimate from the unit files and the active units, since only root can ask NixOS.
    pub units: UnitChanges,
    pub packages: Vec<Difference>,
    pub old_size: u64,
    pub new_size: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct Systems<'a> {
    pub running: &'a StorePath,
    pub built: &'a StorePath,
    pub run: &'a Path,
}

impl Impact {
    /// `None` when Nix cannot read the closure of a system.
    #[must_use = "only compares"]
    pub fn of(exec: &Context, systems: Systems<'_>, boot_free: Option<u64>) -> Option<Self> {
        let Systems {
            running,
            built,
            run,
        } = systems;

        let new = BuiltSystem::read(exec, run, built)?;
        let findings = findings(&new, &NodeRoom::here(run, boot_free, &new));

        if running == built {
            return Some(Self {
                same: true,
                findings,
                ..Self::default()
            });
        }

        let old = BuiltSystem::read(exec, run, running)?;
        let (before, after) = (Path::new(running.as_str()), Path::new(built.as_str()));

        // The units of this machine say nothing about a system that is only recorded.
        let active = (run == Path::new(RUN))
            .then(|| units::active(exec))
            .flatten();

        Some(Self {
            same: false,
            findings,
            firewall: firewall::change(before, after),
            removed_users: users::removed(before, after),
            units: units::changes(before, after, active.as_ref()),
            packages: difference(sizes(&old), sizes(&new)),
            old_size: total(&old),
            new_size: total(&new),
        })
    }

    /// Units whose stop or restart ends the graphical session.
    pub fn session_units(&self) -> impl Iterator<Item = &str> {
        self.units
            .stop
            .iter()
            .chain(&self.units.restart)
            .map(drakeflake_fleet::UnitName::as_str)
            .filter(|unit| DISPLAY.contains(unit))
    }
}

fn sizes(system: &BuiltSystem) -> impl Iterator<Item = (&str, u64)> {
    system
        .closure
        .iter()
        .map(|(path, size)| (path.as_str(), *size))
}

fn total(system: &BuiltSystem) -> u64 {
    system.closure.iter().map(|(_, size)| size).sum()
}

/// The first word of `text` that is a store path with this end.
fn store_file<'a>(text: &'a str, end: &str) -> Option<&'a Path> {
    text.split(|ch: char| ch.is_whitespace() || ['"', '\'', '='].contains(&ch))
        .map(|word| word.trim_start_matches(['@', '-', '+', '!', ':']))
        .find_map(|word| {
            let path = word.get(..word.find(end)? + end.len())?;
            path.starts_with('/').then_some(Path::new(path))
        })
}

#[cfg(test)]
mod tests;
