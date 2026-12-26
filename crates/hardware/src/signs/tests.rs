use std::path::Path;

use super::*;
use crate::{Disk, Machine, PciAddress, PciDevice};

fn laptop() -> Facts {
    Facts {
        machine: Machine {
            vendor: "LENOVO".to_owned(),
            model: "ThinkPad T480".to_owned(),
            board: String::new(),
            cpu: Some(Cpu::Intel),
        },
        platform: Some(Platform::Real),
        firmware: Some(Firmware::Uefi),
        pci: Some(vec![PciDevice {
            address: PciAddress {
                domain: 0,
                bus: 1,
                device: 0,
                function: 0,
            },
            vendor: Some(0x10de),
            device: Some(0x1d10),
            class: Some(0x03_0200),
            driver: None,
            module: None,
            modalias: None,
        }]),
        usb: Some(vec![UsbDevice {
            vendor: Some(0x06cb),
            product: Some(0x009a),
            classes: [0xff].into(),
            modalias: None,
        }]),
        batteries: Some(vec!["BAT0".to_owned()]),
        disks: Some(vec![Disk {
            name: "nvme0n1".to_owned(),
            medium: None,
            trim: true,
            removable: false,
        }]),
        bluetooth: Some(vec!["hci0".to_owned()]),
        virtualisation: Some(Virtualisation::Vmx),
        ..Facts::read(Path::new("/nonexistent"))
    }
}

#[test]
fn a_laptop_shows_what_it_has() {
    let known = Configured {
        fingerprint_readers: vec!["06CB:009A".to_owned()],
        ..Configured::default()
    };

    let signs = [
        Sign::Real,
        Sign::Intel,
        Sign::Graphics,
        Sign::Nvidia,
        Sign::Uefi,
        Sign::Trim,
        Sign::Battery,
        Sign::Bluetooth,
        Sign::Fingerprint,
        Sign::Vmx,
    ];

    assert_eq!(laptop().signs(Some(&known)), signs);
    assert!(
        !laptop()
            .signs(Some(&Configured::default()))
            .contains(&Sign::Fingerprint)
    );
}

#[test]
fn a_virtual_machine_shows_nothing_its_host_takes_care_of() {
    let guest = Facts {
        platform: Some(Platform::Virtual),
        ..laptop()
    };

    assert_eq!(
        guest.signs(None),
        [
            Sign::Graphics,
            Sign::Nvidia,
            Sign::Trim,
            Sign::Bluetooth,
            Sign::Vmx,
        ]
    );
}

#[test]
fn a_removable_disk_asks_for_nothing() {
    let mut facts = laptop();
    facts.disks.as_mut().unwrap()[0].removable = true;

    assert!(!facts.signs(None).contains(&Sign::Trim));
}

#[test]
fn an_unknown_computer_counts_as_a_real_one() {
    assert_eq!(
        Facts::read(Path::new("/nonexistent")).signs(None),
        [Sign::Real]
    );
}
