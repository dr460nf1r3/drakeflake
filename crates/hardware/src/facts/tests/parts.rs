use super::*;
use crate::{DeviceKind, Medium};

#[test]
fn only_disks_with_hardware_behind_them_count() {
    let root = Root::new(&[
        ("sys/block/nvme0n1/queue/rotational", "0\n"),
        (
            "sys/block/nvme0n1/queue/discard_max_bytes",
            "2199023255040\n",
        ),
        ("sys/block/nvme0n1/removable", "0\n"),
        ("sys/block/sda/queue/rotational", "1\n"),
        ("sys/block/sda/queue/discard_max_bytes", "0\n"),
        ("sys/block/sda/removable", "1\n"),
        ("sys/block/zram0/queue/discard_max_bytes", "4096\n"),
    ]);

    root.folder("sys/block/nvme0n1/device");
    root.folder("sys/block/sda/device");

    assert_eq!(
        root.facts().disks.unwrap(),
        [
            Disk {
                name: "nvme0n1".to_owned(),
                medium: Some(Medium::Solid),
                trim: true,
                removable: false,
            },
            Disk {
                name: "sda".to_owned(),
                medium: Some(Medium::Rotating),
                trim: false,
                removable: true,
            },
        ]
    );
}

#[test]
fn names_of_disks_lead_to_their_device_and_serial_numbers_stay_unread() {
    let root = Root::new(&[]);

    for (name, target) in [
        ("dev/disk/by-uuid/1234-ABCD", "../../nvme0n1p1"),
        ("dev/disk/by-id/nvme-Disk_SERIAL", "../../nvme0n1"),
        ("dev/mapper/root", "../dm-0"),
    ] {
        let link = root.0.path().join(name);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        symlink(target, link).unwrap();
    }

    assert_eq!(
        root.facts().disk_links.unwrap(),
        [
            (
                "/dev/disk/by-uuid/1234-ABCD".into(),
                "/dev/nvme0n1p1".into()
            ),
            ("/dev/mapper/root".into(), "/dev/dm-0".into()),
        ]
        .into()
    );
}

#[test]
fn secure_boot_is_the_byte_behind_the_attributes() {
    let variable = "sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c";

    let cases: [(&[u8], Option<SecureBoot>); 4] = [
        (&[6, 0, 0, 0, 1], Some(SecureBoot::On)),
        (&[6, 0, 0, 0, 0], Some(SecureBoot::Off)),
        (&[6, 0, 0, 0, 7], None),
        (&[1, 1], None),
    ];

    for (bytes, expected) in cases {
        let root = Root::new(&[]);
        root.write(variable, bytes);
        assert_eq!(root.facts().secure_boot, expected, "{bytes:?}");
    }
}

#[test]
fn adapters_tpm_memory_and_processor_flags_are_read() {
    let root = Root::new(&[
        ("sys/class/tpm/tpm0/tpm_version_major", "2\n"),
        (
            "proc/meminfo",
            "MemTotal:       16294532 kB\nMemFree: 1 kB\n",
        ),
        ("proc/cpuinfo", "flags\t\t: fpu vmx sse\n"),
        ("proc/acpi/button/lid/LID0/state", "state:      open\n"),
    ]);

    root.folder("sys/class/ieee80211/phy0");
    root.folder("sys/class/bluetooth/hci0");

    let facts = root.facts();

    assert_eq!(facts.tpm, Some(2));
    assert_eq!(facts.memory, Some(16_294_532 * 1024));
    assert_eq!(facts.virtualisation, Some(Virtualisation::Vmx));
    assert_eq!(facts.wireless, Some(vec!["phy0".to_owned()]));
    assert_eq!(facts.bluetooth, Some(vec!["hci0".to_owned()]));
    assert_eq!(facts.chassis, None);
    assert!(facts.is_laptop());
}

#[test]
fn a_folder_that_is_shown_twice_is_no_disk_of_its_own() {
    let root = Root::new(&[(
        "proc/self/mountinfo",
        "1 0 0:32 /@home /home rw - btrfs /dev/sda2 rw,subvolid=257,subvol=/@home\n\
         2 0 0:32 /@home/alice /srv rw - btrfs /dev/sda2 rw,subvolid=257,subvol=/@home\n\
         3 0 8:1 / /data rw - ext4 /dev/sdb1 rw\n\
         4 0 8:1 /etc /etc rw - ext4 /dev/sdb1 rw\n",
    )]);

    let binds: Vec<bool> = root
        .facts()
        .mounts
        .unwrap()
        .iter()
        .map(|mount| mount.is_bind)
        .collect();

    assert_eq!(binds, [false, true, false, true]);
}

#[test]
fn a_driver_leads_to_its_module() {
    let root = Root::new(&[(
        "sys/bus/pci/devices/0000:00:14.0/modalias",
        "pci:v00008086\n",
    )]);

    let dir = root.0.path().join("sys/bus/pci/devices/0000:00:14.0");
    let driver = root.0.path().join("sys/bus/pci/drivers/xhci_hcd");

    root.write("sys/bus/pci/devices/0000:00:14.0/class", b"0x0c0330\n");
    fs::create_dir_all(&driver).unwrap();
    symlink("../../../../module/xhci_pci", driver.join("module")).unwrap();
    symlink("../../drivers/xhci_hcd", dir.join("driver")).unwrap();
    root.pci("0000:01:00.0", ["0x0d1100", "0x8086", "0x0a2b"], None);

    let pci = root.facts().pci.unwrap();

    assert_eq!(pci[0].driver.as_deref(), Some("xhci_hcd"));
    assert_eq!(pci[0].module.as_deref(), Some("xhci_pci"));
    assert_eq!(pci[0].modalias.as_deref(), Some("pci:v00008086"));
    assert!(pci[0].is_needed_to_start());
    assert_eq!(pci[1].kind(), Some(DeviceKind::Bluetooth));
    assert_eq!(pci[1].id().as_deref(), Some("8086:0a2b"));
}
