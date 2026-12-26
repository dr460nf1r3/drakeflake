use std::collections::BTreeSet;
use std::path::Path;

use crate::files::{entries, hex, value};

const DEVICES: &str = "sys/bus/usb/devices";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsbDevice {
    pub vendor: Option<u16>,
    pub product: Option<u16>,
    /// Classes of the device and of its interfaces. A printer names its class on the interface only.
    pub classes: BTreeSet<u8>,
    /// Of the first interface, since the kernel gives the device itself none.
    pub modalias: Option<String>,
}

impl UsbDevice {
    /// Vendor and product, such as `06cb:00bd`.
    #[must_use = "only writes the ids"]
    pub fn id(&self) -> Option<String> {
        Some(format!("{:04x}:{:04x}", self.vendor?, self.product?))
    }
}

pub fn usb_devices(root: &Path) -> Option<Vec<UsbDevice>> {
    // The interfaces of `1-2` are its neighbours `1-2:1.0`, `1-2:1.1` and so on.
    let (interfaces, devices): (Vec<_>, Vec<_>) = entries(&root.join(DEVICES))?
        .into_iter()
        .partition(|(name, _)| name.contains(':'));

    Some(
        devices
            .into_iter()
            .map(|(name, path)| {
                let own: Vec<&Path> = interfaces
                    .iter()
                    .filter(|(interface, _)| {
                        interface
                            .split_once(':')
                            .is_some_and(|(device, _)| device == name)
                    })
                    .map(|(_, interface)| interface.as_path())
                    .collect();

                UsbDevice {
                    vendor: hex(&path.join("idVendor")),
                    product: hex(&path.join("idProduct")),
                    classes: own
                        .iter()
                        .filter_map(|interface| hex(&interface.join("bInterfaceClass")))
                        .chain(hex(&path.join("bDeviceClass")))
                        .filter(|class| *class != 0)
                        .collect(),
                    modalias: own
                        .iter()
                        .find_map(|interface| value(&interface.join("modalias"))),
                }
            })
            .collect(),
    )
}
