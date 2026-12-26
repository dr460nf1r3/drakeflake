use std::path::{Path, PathBuf};

use crate::files::{entries, value};
use crate::machine::{DMI, Machine, Platform};
use crate::mounts::{Mount, mounts, swaps};
use crate::pci::{PciDevice, pci_devices};
use crate::usb::{UsbDevice, usb_devices};

const FIRMWARE: &str = "sys/firmware";
const POWER: &str = "sys/class/power_supply";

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chassis {
    Laptop,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Firmware {
    Uefi,
    Bios,
}

impl Facts {
    /// Reads `/sys` and `/proc` below `root`.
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
        }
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

fn firmware(root: &Path) -> Option<Firmware> {
    let names = entries(&root.join(FIRMWARE))?;

    Some(if names.iter().any(|(name, _)| name == "efi") {
        Firmware::Uefi
    } else {
        Firmware::Bios
    })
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

#[cfg(test)]
mod tests;
