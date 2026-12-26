use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::boot::{Firmware, SecureBoot, firmware, secure_boot, tpm};
use crate::disks::{Disk, disk_links, disks};
use crate::files::{entries, value};
use crate::machine::{DMI, Machine, Platform, Virtualisation, virtualisation};
use crate::mounts::{Mount, mounts, swaps};
use crate::pci::{PciDevice, pci_devices};
use crate::usb::{UsbDevice, usb_devices};

const POWER: &str = "sys/class/power_supply";
const WIRELESS: &str = "sys/class/ieee80211";
const BLUETOOTH: &str = "sys/class/bluetooth";
const LID: &str = "proc/acpi/button/lid";
const MEMORY: &str = "proc/meminfo";

/// `None` means unknown: the file is missing, cannot be read or makes no sense.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facts {
    pub machine: Machine,
    pub platform: Option<Platform>,
    pub chassis: Option<Chassis>,
    pub firmware: Option<Firmware>,
    pub pci: Option<Vec<PciDevice>>,
    pub usb: Option<Vec<UsbDevice>>,
    /// Names such as `BAT0`, without the batteries of mice and headsets.
    pub batteries: Option<Vec<String>>,
    pub mounts: Option<Vec<Mount>>,
    pub swaps: Option<Vec<PathBuf>>,
    pub disks: Option<Vec<Disk>>,
    /// The names of file systems and partitions, with the device each one stands for.
    pub disk_links: Option<BTreeMap<PathBuf, PathBuf>>,
    pub secure_boot: Option<SecureBoot>,
    /// The major version of the TPM.
    pub tpm: Option<u8>,
    /// Names such as `phy0`.
    pub wireless: Option<Vec<String>>,
    /// Names such as `hci0`.
    pub bluetooth: Option<Vec<String>>,
    pub has_lid: bool,
    /// In bytes, without what the firmware keeps.
    pub memory: Option<u64>,
    pub virtualisation: Option<Virtualisation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chassis {
    Laptop,
    Other,
}

impl Facts {
    /// Reads `/sys`, `/proc` and `/dev` below `root`.
    #[must_use = "only reads files"]
    pub fn read(root: &Path) -> Self {
        let (machine, platform) = Machine::with_platform(root);

        Self {
            machine,
            platform,
            chassis: chassis(root),
            firmware: firmware(root),
            pci: pci_devices(root),
            usb: usb_devices(root),
            batteries: batteries(root),
            mounts: mounts(root),
            swaps: swaps(root),
            disks: disks(root),
            disk_links: disk_links(root),
            secure_boot: secure_boot(root),
            tpm: tpm(root),
            wireless: names(&root.join(WIRELESS)),
            bluetooth: names(&root.join(BLUETOOTH)),
            has_lid: names(&root.join(LID)).is_some_and(|lids| !lids.is_empty()),
            memory: memory(root),
            virtualisation: virtualisation(root),
        }
    }

    /// Also a computer with a lid whose maker gave no chassis type.
    #[must_use = "only looks at the facts"]
    pub fn is_laptop(&self) -> bool {
        self.chassis == Some(Chassis::Laptop) || self.has_lid
    }

    /// Two chips in a hybrid laptop.
    pub fn graphics(&self) -> impl Iterator<Item = &PciDevice> {
        self.pci
            .iter()
            .flatten()
            .filter(|device| device.is_graphics())
    }
}

/// The numbers are those of the SMBIOS specification, where 1 is "other" and 2 is "unknown".
fn chassis(root: &Path) -> Option<Chassis> {
    match value(&root.join(DMI).join("chassis_type"))?.parse().ok()? {
        0_u8..=2 => None,
        8..=10 | 14 | 31 | 32 => Some(Chassis::Laptop),
        _ => Some(Chassis::Other),
    }
}

fn batteries(root: &Path) -> Option<Vec<String>> {
    let supplies = entries(&root.join(POWER))?;

    Some(
        supplies
            .into_iter()
            .filter(|(_, path)| {
                value(&path.join("type")).as_deref() == Some("Battery")
                    && value(&path.join("scope")).as_deref() != Some("Device")
            })
            .map(|(name, _)| name)
            .collect(),
    )
}

fn names(dir: &Path) -> Option<Vec<String>> {
    Some(entries(dir)?.into_iter().map(|(name, _)| name).collect())
}

fn memory(root: &Path) -> Option<u64> {
    let text = fs::read_to_string(root.join(MEMORY)).ok()?;

    let kibibytes: u64 = text
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;

    kibibytes.checked_mul(1024)
}

#[cfg(test)]
mod tests;
