//! The status script and what its sections say about one node. Every line is untrusted node output.

mod exec;
mod facts;

use std::collections::BTreeMap;

use drakeflake_units::UnitName;
pub use exec::{labelled, nodes_in, reach_of};
pub use facts::clean;
use facts::{Df, VersionJson};

use crate::checks::StorePath;

/// Sent through `sh -c` as one quoted word. It reads, never writes, and never exits 255.
pub const STATUS_SCRIPT: &str = include_str!("script/status.sh");
const MARK: &str = "@@drakeflake ";
const MAX_FAILED_UNITS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reboot {
    Needed,
    NotNeeded,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestLive {
    /// The running system is not the boot default, as after `colmena apply test`.
    Live,
    NotLive,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Escalation {
    /// `sudo` refused before the script ran, as it does for a non-root user without passwordless rights.
    Refused,
    NotInvolved,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reach {
    Online(Box<NodeStatus>),
    /// ssh could not reach the node, or nothing came back before the timeout. Holds ssh's last line.
    Offline(Option<String>),
    /// The node answered but printed no sections. Holds its last line.
    Failed(Escalation, Option<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeStatus {
    pub current: Option<StorePath>,
    pub profile: Option<StorePath>,
    pub reboot: Reboot,
    pub kernel: Option<String>,
    pub uptime_seconds: Option<u64>,
    pub state: Option<String>,
    pub failed_units: Vec<UnitName>,
    /// `configurationRevision` from `nixos-version --json`, when the flake records it.
    pub revision: Option<String>,
    pub nixpkgs_revision: Option<String>,
    pub nixos_version: Option<String>,
    /// Seconds since the epoch, from the mtime of the system profile.
    pub deployed: Option<i64>,
    /// Free KiB of the file systems that hold `/` and `/nix`.
    pub root_free: Option<u64>,
    pub nix_free: Option<u64>,
}

impl NodeStatus {
    #[must_use = "only looks at what the node answered"]
    pub const fn is_nixos(&self) -> bool {
        self.current.is_some() || self.nixos_version.is_some()
    }

    #[must_use = "only compares the systems"]
    pub fn test_live(&self) -> TestLive {
        match (&self.current, &self.profile) {
            (Some(current), Some(profile)) if current != profile => TestLive::Live,
            (Some(_), Some(_)) => TestLive::NotLive,
            _ => TestLive::Unknown,
        }
    }

    /// Reads the script's output. `None` when it holds no section at all.
    pub fn from_lines<'a>(output: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        let sections = sections(output);

        if sections.is_empty() {
            return None;
        }

        let first = |name: &str| sections.get(name)?.first().copied();
        let path = |name: &str| first(name)?.trim().parse().ok();
        let text = |name: &str| clean(first(name)?);
        let parts = |prefix: &str| {
            ["kernel", "initrd", "kernel-modules"].map(|part| text(&format!("{prefix}-{part}")))
        };

        let version = first("version").map(VersionJson::read).unwrap_or_default();
        let disk = Df::read(sections.get("disk").map_or(&[][..], Vec::as_slice));

        Some(Self {
            current: path("current"),
            profile: path("profile"),
            reboot: reboot(&parts("booted"), &parts("current")),
            kernel: text("kernel"),
            uptime_seconds: first("uptime").and_then(facts::uptime),
            state: text("state"),
            failed_units: sections
                .get("failed")
                .into_iter()
                .flatten()
                .filter_map(|line| line.split_whitespace().next()?.parse().ok())
                .take(MAX_FAILED_UNITS)
                .collect(),
            revision: version.configuration_revision,
            nixpkgs_revision: version.nixpkgs_revision,
            nixos_version: version.nixos_version,
            deployed: first("deployed").and_then(|line| line.trim().parse().ok()),
            root_free: disk.root,
            nix_free: disk.nix,
        })
    }
}

/// The non-empty lines under each `@@drakeflake <name>` mark. Lines before the first mark are left out.
pub fn sections<'a>(output: impl IntoIterator<Item = &'a str>) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut sections: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut open: Option<&str> = None;

    for line in output {
        match (line.strip_prefix(MARK), open) {
            (Some(name), _) => {
                let name = name.trim();
                sections.entry(name).or_default();
                open = Some(name);
            }
            (None, Some(name)) if !line.trim().is_empty() => {
                sections.entry(name).or_default().push(line);
            }
            (None, _) => {}
        }
    }

    sections
}

/// Kernel, initrd and modules of the booted system against the running one.
fn reboot(booted: &[Option<String>], current: &[Option<String>]) -> Reboot {
    let known: Vec<bool> = booted
        .iter()
        .zip(current)
        .filter_map(|(booted, current)| Some(booted.as_ref()? == current.as_ref()?))
        .collect();

    if known.contains(&false) {
        Reboot::Needed
    } else if known.is_empty() {
        Reboot::Unknown
    } else {
        Reboot::NotNeeded
    }
}

#[cfg(test)]
mod tests;
