use core::fmt;
use std::path::Path;

use drakeflake_hardware::{Cpu, Facts, Firmware, GraphicsVendor};
use serde::Deserialize;

/// Something in this computer without which an answer makes no sense.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Need {
    Battery,
    Laptop,
    Lid,
    Bluetooth,
    Wifi,
    Uefi,
    /// Processors.
    Intel,
    Amd,
    /// The processor can run virtual machines.
    Kvm,
    IntelGraphics,
    AmdGraphics,
    NvidiaGraphics,
    /// A chip of NVIDIA next to one of Intel or AMD.
    HybridGraphics,
    /// The file system of `/home`.
    Btrfs,
    Zfs,
    /// Btrfs or ZFS.
    Snapshots,
}

impl Need {
    #[must_use = "only looks at the facts"]
    pub fn is_met(self, facts: &Facts) -> bool {
        let has = |vendor| {
            facts
                .graphics()
                .any(|chip| chip.graphics_vendor() == Some(vendor))
        };

        let some = |names: &Option<Vec<String>>| names.iter().flatten().next().is_some();

        match self {
            Self::Battery => some(&facts.batteries),
            Self::Laptop => facts.is_laptop(),
            Self::Lid => facts.has_lid,
            Self::Bluetooth => some(&facts.bluetooth),
            Self::Wifi => some(&facts.wireless),
            Self::Uefi => facts.firmware == Some(Firmware::Uefi),
            Self::Intel => facts.machine.cpu == Some(Cpu::Intel),
            Self::Amd => facts.machine.cpu == Some(Cpu::Amd),
            Self::Kvm => facts.virtualisation.is_some(),
            Self::IntelGraphics => has(GraphicsVendor::Intel),
            Self::AmdGraphics => has(GraphicsVendor::Amd),
            Self::NvidiaGraphics => has(GraphicsVendor::Nvidia),
            Self::HybridGraphics => {
                has(GraphicsVendor::Nvidia)
                    && (has(GraphicsVendor::Intel) || has(GraphicsVendor::Amd))
            }
            Self::Btrfs => home_file_system(facts) == Some("btrfs"),
            Self::Zfs => home_file_system(facts) == Some("zfs"),
            Self::Snapshots => Self::Btrfs.is_met(facts) || Self::Zfs.is_met(facts),
        }
    }

    /// Its settings name a part of the computer, so they cannot be written for another one.
    #[must_use = "only looks at the need"]
    pub const fn names_a_part(self) -> bool {
        matches!(self, Self::Battery | Self::HybridGraphics)
    }
}

/// As in the data files.
impl fmt::Display for Need {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Battery => "battery",
            Self::Laptop => "laptop",
            Self::Lid => "lid",
            Self::Bluetooth => "bluetooth",
            Self::Wifi => "wifi",
            Self::Uefi => "uefi",
            Self::Intel => "intel",
            Self::Amd => "amd",
            Self::Kvm => "kvm",
            Self::IntelGraphics => "intel-graphics",
            Self::AmdGraphics => "amd-graphics",
            Self::NvidiaGraphics => "nvidia-graphics",
            Self::HybridGraphics => "hybrid-graphics",
            Self::Btrfs => "btrfs",
            Self::Zfs => "zfs",
            Self::Snapshots => "snapshots",
        })
    }
}

fn home_file_system(facts: &Facts) -> Option<&str> {
    facts
        .mounts
        .iter()
        .flatten()
        .filter(|mount| Path::new("/home").starts_with(&mount.point))
        .max_by_key(|mount| mount.point.as_os_str().len())
        .map(|mount| mount.kind.as_str())
}

#[cfg(test)]
mod tests;
