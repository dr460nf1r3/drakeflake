mod parts;

use std::fs;
use std::os::unix::fs::symlink;

use tempfile::TempDir;

use super::*;
use crate::{Cpu, GraphicsVendor, PciAddress};

const REAL_AMD: &str = "vendor_id\t: AuthenticAMD\nflags\t\t: fpu svm\n";

struct Root(TempDir);

impl Root {
    fn new(files: &[(&str, &str)]) -> Self {
        let root = Self(tempfile::tempdir().unwrap());

        for (path, text) in files {
            root.write(path, text.as_bytes());
        }

        root
    }

    fn write(&self, path: &str, bytes: &[u8]) {
        let path = self.0.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn folder(&self, path: &str) {
        fs::create_dir_all(self.0.path().join(path)).unwrap();
    }

    fn pci(&self, address: &str, [class, vendor, device]: [&str; 3], driver: Option<&str>) {
        let dir = format!("sys/bus/pci/devices/{address}");

        for (name, id) in [("class", class), ("vendor", vendor), ("device", device)] {
            self.write(&format!("{dir}/{name}"), format!("{id}\n").as_bytes());
        }

        if let Some(name) = driver {
            let target = format!("../../../bus/pci/drivers/{name}");
            symlink(target, self.0.path().join(dir).join("driver")).unwrap();
        }
    }

    fn facts(&self) -> Facts {
        Facts::read(self.0.path())
    }
}

fn graphics(facts: &Facts) -> Vec<(Option<GraphicsVendor>, Option<&str>)> {
    facts
        .graphics()
        .map(|chip| (chip.graphics_vendor(), chip.driver.as_deref()))
        .collect()
}

#[test]
fn a_desktop_has_one_graphics_chip_and_no_battery() {
    let root = Root::new(&[
        ("sys/class/dmi/id/sys_vendor", "ASUS\n"),
        ("sys/class/dmi/id/product_name", "PRIME X570-P\n"),
        ("sys/class/dmi/id/chassis_type", "3\n"),
        ("proc/cpuinfo", REAL_AMD),
        ("sys/class/power_supply/hidpp_battery_0/type", "Battery\n"),
        ("sys/class/power_supply/hidpp_battery_0/scope", "Device\n"),
        ("proc/swaps", "Filename\tType\tSize\tUsed\tPriority\n"),
    ]);

    root.folder("sys/firmware/acpi");
    root.pci(
        "0000:0a:00.0",
        ["0x030000", "0x1002", "0x73bf"],
        Some("amdgpu"),
    );
    root.pci(
        "0000:0a:00.1",
        ["0x040300", "0x1002", "0xab28"],
        Some("snd_hda_intel"),
    );
    root.pci("0000:04:00.0", ["0x028000", "0x14c3", "0x0616"], None);

    let facts = root.facts();

    assert_eq!(facts.machine.model, "PRIME X570-P");
    assert_eq!(facts.machine.cpu, Some(Cpu::Amd));
    assert_eq!(facts.platform, Some(Platform::Real));
    assert_eq!(facts.chassis, Some(Chassis::Other));
    assert_eq!(facts.firmware, Some(Firmware::Bios));
    assert_eq!(
        graphics(&facts),
        [(Some(GraphicsVendor::Amd), Some("amdgpu"))]
    );
    assert_eq!(facts.pci.unwrap()[0].driver, None);
    assert_eq!(facts.batteries, Some(Vec::new()));
    assert_eq!(facts.swaps, Some(Vec::new()));
}

#[test]
fn a_hybrid_laptop_names_both_chips_and_its_battery() {
    let root = Root::new(&[
        ("sys/class/dmi/id/chassis_type", "10\n"),
        ("sys/class/power_supply/ADP1/type", "Mains\n"),
        ("sys/class/power_supply/BATT/type", "Battery\n"),
        (
            "proc/self/mountinfo",
            "36 1 0:32 /@ / rw,relatime shared:1 - btrfs /dev/mapper/root rw,subvol=/@\n\
             41 36 8:17 / /mnt/My\\040Disk\\134040 rw - ext4 /dev/sdb1 rw\n",
        ),
        (
            "proc/swaps",
            "Filename\tType\tSize\tUsed\tPriority\n/swap\\040file   file\t\t4194300\t0\t-1\n",
        ),
    ]);

    root.folder("sys/firmware/efi/efivars");
    root.pci(
        "10000:01:00.0",
        ["0x030200", "0x10de", "0x2520"],
        Some("nvidia"),
    );
    root.pci(
        "0000:00:1f.6",
        ["0x030000", "0x8086", "0x46a6"],
        Some("i915"),
    );

    let facts = root.facts();

    assert_eq!(facts.chassis, Some(Chassis::Laptop));
    assert_eq!(facts.firmware, Some(Firmware::Uefi));
    assert_eq!(facts.batteries, Some(vec!["BATT".to_owned()]));
    assert_eq!(
        graphics(&facts),
        [
            (Some(GraphicsVendor::Intel), Some("i915")),
            (Some(GraphicsVendor::Nvidia), Some("nvidia")),
        ]
    );
    assert_eq!(
        facts.graphics().next().unwrap().address,
        PciAddress {
            domain: 0,
            bus: 0,
            device: 31,
            function: 6,
        }
    );
    assert_eq!(
        facts.mounts.unwrap(),
        [
            ("/", "btrfs", "/dev/mapper/root"),
            (r"/mnt/My Disk\040", "ext4", "/dev/sdb1"),
        ]
        .map(|(point, kind, device)| Mount {
            point: point.into(),
            kind: kind.to_owned(),
            device: device.to_owned(),
            is_bind: false,
        })
    );
    assert_eq!(facts.swaps, Some(vec!["/swap file".into()]));
}

#[test]
fn a_usb_device_has_the_classes_of_its_own_interfaces() {
    let root = Root::new(&[
        ("sys/bus/usb/devices/1-2/idVendor", "03f0\n"),
        ("sys/bus/usb/devices/1-2/idProduct", "2b17\n"),
        ("sys/bus/usb/devices/1-2/bDeviceClass", "00\n"),
        ("sys/bus/usb/devices/1-2:1.0/bInterfaceClass", "07\n"),
        ("sys/bus/usb/devices/1-2:1.0/modalias", "usb:v03F0p2B17\n"),
        ("sys/bus/usb/devices/1-2:1.1/bInterfaceClass", "ff\n"),
        ("sys/bus/usb/devices/1-2.1/idVendor", "05e3\n"),
        ("sys/bus/usb/devices/1-2.1/bDeviceClass", "09\n"),
        ("sys/bus/usb/devices/1-2.1:1.0/bInterfaceClass", "09\n"),
    ]);

    assert_eq!(
        root.facts().usb.unwrap(),
        [
            UsbDevice {
                vendor: Some(0x03f0),
                product: Some(0x2b17),
                classes: [0x07, 0xff].into(),
                modalias: Some("usb:v03F0p2B17".to_owned()),
            },
            UsbDevice {
                vendor: Some(0x05e3),
                product: None,
                classes: [0x09].into(),
                modalias: None,
            },
        ]
    );
}

#[test]
fn a_machine_without_dmi_data_keeps_its_other_facts() {
    let root = Root::new(&[
        ("proc/cpuinfo", REAL_AMD),
        ("sys/class/power_supply/BAT1/type", "Battery\n"),
    ]);

    let facts = root.facts();

    assert_eq!(facts.machine.vendor, "");
    assert_eq!(facts.machine.cpu, Some(Cpu::Amd));
    assert_eq!(facts.platform, Some(Platform::Real));
    assert_eq!(facts.chassis, None);
    assert_eq!(facts.batteries, Some(vec!["BAT1".to_owned()]));
}

#[test]
fn a_virtual_machine_is_named_as_one() {
    let root = Root::new(&[
        ("sys/class/dmi/id/sys_vendor", "QEMU\n"),
        ("sys/class/dmi/id/product_name", "Standard PC\n"),
    ]);

    let facts = root.facts();

    assert_eq!(facts.platform, Some(Platform::Virtual));
    assert_eq!(facts.machine.model, "Standard PC");
}

#[test]
fn an_empty_root_leaves_everything_unknown() {
    assert_eq!(
        Root::new(&[]).facts(),
        Facts {
            machine: Machine {
                vendor: String::new(),
                model: String::new(),
                board: String::new(),
                cpu: None,
            },
            platform: None,
            chassis: None,
            firmware: None,
            pci: None,
            usb: None,
            batteries: None,
            mounts: None,
            swaps: None,
            disks: None,
            disk_links: None,
            secure_boot: None,
            tpm: None,
            wireless: None,
            bluetooth: None,
            has_lid: false,
            memory: None,
            virtualisation: None,
        }
    );
}

/// A folder in the place of a file cannot be read, also when root runs the test.
#[test]
fn broken_files_are_unknown_and_stop_nothing() {
    let root = Root::new(&[
        ("sys/class/dmi/id/chassis_type", "laptop\n"),
        ("sys/class/power_supply/BAT0/type", "Battery\n"),
        ("sys/bus/usb/devices/1-1/idVendor", "\n"),
        ("sys/bus/pci/devices/nonsense/vendor", "0x10de\n"),
        (
            "proc/self/mountinfo",
            "36 1 0:32\n - \n36 1 8:1 / /a rw - ext4 /dev/sda1 rw\n",
        ),
        ("sys/firmware", "a file\n"),
    ]);

    root.write("sys/class/dmi/id/sys_vendor", b"\xff\xfe\n");
    root.folder("sys/class/dmi/id/product_name");
    root.folder("sys/class/power_supply/BAT1/type");
    root.folder("proc/cpuinfo");
    root.folder("proc/swaps");
    root.pci("0000:01:00.0", ["0x030000", "0x10de0000", "GPU"], None);

    let facts = root.facts();
    let pci = facts.pci.as_deref().unwrap();

    assert_eq!(facts.machine.vendor, "");
    assert_eq!(facts.machine.model, "");
    assert_eq!(facts.machine.cpu, None);
    assert_eq!(facts.platform, None);
    assert_eq!(facts.chassis, None);
    assert_eq!(facts.firmware, None);
    assert_eq!(facts.batteries, Some(vec!["BAT0".to_owned()]));
    assert_eq!(facts.usb.as_deref().unwrap()[0].vendor, None);
    assert_eq!(pci.len(), 1);
    assert_eq!((pci[0].vendor, pci[0].device), (None, None));
    assert_eq!(graphics(&facts), [(None, None)]);
    assert_eq!(facts.mounts.unwrap().len(), 1);
    assert_eq!(facts.swaps, None);
}
