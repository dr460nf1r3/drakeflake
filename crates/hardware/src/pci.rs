use core::fmt;
use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::files::{entries, hex, value};

const DEVICES: &str = "sys/bus/pci/devices";
const STORAGE_CLASS: u32 = 0x01;
const NETWORK_CLASS: u32 = 0x02;
const DISPLAY_CLASS: u32 = 0x03;
const SOUND_CLASS: u32 = 0x04;
const FIREWIRE_CLASS: u32 = 0x0c00;
const USB_CLASS: u32 = 0x0c03;
const BLUETOOTH_CLASS: u32 = 0x0d11;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PciDevice {
    pub address: PciAddress,
    pub vendor: Option<u16>,
    pub device: Option<u16>,
    /// Class, subclass and interface, such as `0x030000` for a graphics chip.
    pub class: Option<u32>,
    /// The kernel driver in use.
    pub driver: Option<String>,
    /// The module of the driver. `None` for a driver that is part of the kernel.
    pub module: Option<String>,
    pub modalias: Option<String>,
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

/// A device that is of no use without a driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DeviceKind {
    Network,
    Graphics,
    Sound,
    Bluetooth,
}

/// The form of `lspci -D`, such as `0000:01:00.0`.
impl fmt::Display for PciAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04x}:{:02x}:{:02x}.{:x}",
            self.domain, self.bus, self.device, self.function
        )
    }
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

    /// Vendor and device, such as `10de:2520`.
    #[must_use = "only writes the ids"]
    pub fn id(&self) -> Option<String> {
        Some(format!("{:04x}:{:04x}", self.vendor?, self.device?))
    }

    pub(crate) fn is_graphics(&self) -> bool {
        self.base_class() == Some(DISPLAY_CLASS)
    }

    pub(crate) fn kind(&self) -> Option<DeviceKind> {
        match self.base_class()? {
            NETWORK_CLASS => Some(DeviceKind::Network),
            DISPLAY_CLASS => Some(DeviceKind::Graphics),
            SOUND_CLASS => Some(DeviceKind::Sound),
            _ if self.subclass() == Some(BLUETOOTH_CLASS) => Some(DeviceKind::Bluetooth),
            _ => None,
        }
    }

    /// The classes whose modules `nixos-generate-config` puts into the initrd.
    pub(crate) fn is_needed_to_start(&self) -> bool {
        self.base_class() == Some(STORAGE_CLASS)
            || matches!(self.subclass(), Some(FIREWIRE_CLASS | USB_CLASS))
    }

    fn base_class(&self) -> Option<u32> {
        self.class.map(|class| class >> 16_u32)
    }

    fn subclass(&self) -> Option<u32> {
        self.class.map(|class| class >> 8_u32)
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
                driver: target_name(&path.join("driver")),
                module: target_name(&path.join("driver/module")),
                modalias: value(&path.join("modalias")),
            })
        })
        .collect();

    found.sort_by_key(|device| device.address);
    Some(found)
}

fn target_name(link: &Path) -> Option<String> {
    let target = fs::read_link(link).ok()?;
    Some(target.file_name()?.to_string_lossy().into_owned())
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
