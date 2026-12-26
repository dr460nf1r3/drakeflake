use std::fs;
use std::path::Path;

use crate::files::{entries, hex};

const DEVICES: &str = "sys/bus/pci/devices";
const DISPLAY_CLASS: u32 = 0x03;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PciDevice {
    pub address: PciAddress,
    pub vendor: Option<u16>,
    pub device: Option<u16>,
    /// Class, subclass and interface, such as `0x030000` for a graphics chip.
    pub class: Option<u32>,
    /// The kernel driver in use.
    pub driver: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PciAddress {
    pub domain: u32,
    pub bus: u8,
    pub device: u8,
    pub function: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsVendor {
    Amd,
    Intel,
    Nvidia,
}

impl PciDevice {
    /// `None` for a device that is no graphics chip and for other vendors.
    #[must_use = "only compares ids"]
    pub fn graphics_vendor(&self) -> Option<GraphicsVendor> {
        match self.vendor.filter(|_| self.is_graphics())? {
            0x1002 => Some(GraphicsVendor::Amd),
            0x8086 => Some(GraphicsVendor::Intel),
            0x10de => Some(GraphicsVendor::Nvidia),
            _ => None,
        }
    }

    pub(crate) fn is_graphics(&self) -> bool {
        self.class
            .is_some_and(|class| class >> 16_u32 == DISPLAY_CLASS)
    }
}

pub fn pci_devices(root: &Path) -> Option<Vec<PciDevice>> {
    let mut found: Vec<_> = entries(&root.join(DEVICES))?
        .into_iter()
        .filter_map(|(name, path)| {
            Some(PciDevice {
                address: address(&name)?,
                vendor: hex(&path.join("vendor")),
                device: hex(&path.join("device")),
                class: hex(&path.join("class")),
                driver: fs::read_link(path.join("driver"))
                    .ok()
                    .and_then(|link| Some(link.file_name()?.to_string_lossy().into_owned())),
            })
        })
        .collect();

    found.sort_by_key(|device| device.address);
    Some(found)
}

/// Reads `0000:01:00.0`, where every number is hexadecimal.
fn address(name: &str) -> Option<PciAddress> {
    let (domain, rest) = name.split_once(':')?;
    let (bus, slot) = rest.split_once(':')?;
    let (device, function) = slot.split_once('.')?;

    Some(PciAddress {
        domain: u32::from_str_radix(domain, 16).ok()?,
        bus: u8::from_str_radix(bus, 16).ok()?,
        device: u8::from_str_radix(device, 16).ok()?,
        function: u8::from_str_radix(function, 16).ok()?,
    })
}
