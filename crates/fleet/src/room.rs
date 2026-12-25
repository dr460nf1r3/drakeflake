//! Whether a node has what the built system needs: space, folders for its containers, a reboot.

mod built;
mod here;
mod node;

use std::collections::BTreeSet;

pub use built::BuiltSystem;
pub use node::{NodeRoom, RoomRequest};

/// Free space below this after the copy is worth a warning, since Nix and the services of the
/// node write there too.
const TIGHT_BYTES: u64 = 1024 * 1024 * 1024;
const PARTS: [&str; 3] = ["kernel", "initrd", "kernel-modules"];

/// Kernel, initrd and modules of a system, by the target of its links.
pub type BootParts = [Option<String>; PARTS.len()];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Space {
    pub need: u64,
    pub free: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// The new paths do not fit into `/nix`.
    StoreFull(Space),
    StoreTight(Space),
    /// The new kernel and initrd do not fit into `/boot`.
    BootFull(Space),
    /// The new kernel, initrd or modules run only after a reboot.
    Reboot,
    MissingSource {
        container: String,
        path: String,
    },
}

/// What stands out for one node. An unknown fact gives no finding.
#[must_use = "the findings are only collected"]
pub fn findings(built: &BuiltSystem, node: &NodeRoom) -> Vec<Finding> {
    let mut found = Vec::new();

    found.extend(store(built, node));
    found.extend(boot(built, node));

    if differs(&built.parts, &node.booted) {
        found.push(Finding::Reboot);
    }

    let missing: BTreeSet<&str> = node.missing.iter().map(String::as_str).collect();

    found.extend(
        built
            .sources
            .iter()
            .filter(|source| missing.contains(source.path.as_str()))
            .map(|source| Finding::MissingSource {
                container: source.container.clone(),
                path: source.path.clone(),
            }),
    );

    found
}

fn store(built: &BuiltSystem, node: &NodeRoom) -> Option<Finding> {
    if node.closure.is_empty() {
        return None;
    }

    let need = built
        .closure
        .iter()
        .filter(|(path, _)| !node.closure.contains(path))
        .map(|(_, size)| size)
        .sum();

    let space = Space {
        need,
        free: node.nix_free?,
    };

    if space.need > space.free {
        Some(Finding::StoreFull(space))
    } else if space.need > 0 && space.free - space.need < TIGHT_BYTES {
        Some(Finding::StoreTight(space))
    } else {
        None
    }
}

/// The boot loader copies a kernel or an initrd that the running system does not have already.
fn boot(built: &BuiltSystem, node: &NodeRoom) -> Option<Finding> {
    let need = built
        .boot_sizes
        .iter()
        .zip(built.parts.iter().zip(&node.running))
        .filter(|(_, (new, running))| running.is_some() && new != running)
        .map(|(size, _)| size)
        .sum();

    let space = Space {
        need,
        free: node.boot_free?,
    };

    (space.need > space.free).then_some(Finding::BootFull(space))
}

fn differs(new: &BootParts, booted: &BootParts) -> bool {
    new.iter()
        .zip(booted)
        .any(|(new, booted)| new.is_some() && booted.is_some() && new != booted)
}

#[cfg(test)]
mod tests;
