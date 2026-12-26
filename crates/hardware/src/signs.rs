use serde::{Deserialize, Serialize};

use crate::boot::Firmware;
use crate::compare::Configured;
use crate::facts::Facts;
use crate::machine::{Cpu, Platform, Virtualisation};
use crate::pci::GraphicsVendor;
use crate::usb::UsbDevice;

/// What a setting can be proposed for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sign {
    /// No virtual machine.
    Real,
    Amd,
    Intel,
    Graphics,
    Nvidia,
    Uefi,
    Trim,
    Battery,
    Bluetooth,
    Fingerprint,
    Vmx,
    Svm,
}

impl Facts {
    /// A virtual machine gets no sign of what its host takes care of.
    #[must_use = "only looks at the facts"]
    pub fn signs(&self, configured: Option<&Configured>) -> Vec<Sign> {
        let is_real = self.platform != Some(Platform::Virtual);

        let has_nvidia = self
            .graphics()
            .any(|chip| chip.graphics_vendor() == Some(GraphicsVendor::Nvidia));

        let has_trim = self
            .disks
            .iter()
            .flatten()
            .any(|disk| disk.trim && !disk.removable);

        let has_battery = self.batteries.iter().flatten().next().is_some();
        let has_bluetooth = self.bluetooth.iter().flatten().next().is_some();
        let has_reader = configured.is_some_and(|configured| self.has_known_reader(configured));

        [
            (Sign::Real, is_real),
            (Sign::Amd, is_real && self.machine.cpu == Some(Cpu::Amd)),
            (Sign::Intel, is_real && self.machine.cpu == Some(Cpu::Intel)),
            (Sign::Graphics, self.graphics().next().is_some()),
            (Sign::Nvidia, has_nvidia),
            (Sign::Uefi, is_real && self.firmware == Some(Firmware::Uefi)),
            (Sign::Trim, has_trim),
            (Sign::Battery, is_real && has_battery),
            (Sign::Bluetooth, has_bluetooth),
            (Sign::Fingerprint, has_reader),
            (Sign::Vmx, self.virtualisation == Some(Virtualisation::Vmx)),
            (Sign::Svm, self.virtualisation == Some(Virtualisation::Svm)),
        ]
        .into_iter()
        .filter_map(|(sign, holds)| holds.then_some(sign))
        .collect()
    }

    fn has_known_reader(&self, configured: &Configured) -> bool {
        self.usb
            .iter()
            .flatten()
            .filter_map(UsbDevice::id)
            .any(|id| {
                configured
                    .fingerprint_readers
                    .iter()
                    .any(|reader| reader.eq_ignore_ascii_case(&id))
            })
    }
}

#[cfg(test)]
mod tests;
