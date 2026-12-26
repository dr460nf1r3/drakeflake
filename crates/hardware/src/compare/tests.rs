use super::*;
use crate::{Disk, PciAddress, PciDevice};

/// A computer of which nothing is known.
fn nothing() -> Facts {
    Facts::read(Path::new("/nonexistent"))
}

fn links(names: &[(&str, &str)]) -> Facts {
    Facts {
        disk_links: Some(
            names
                .iter()
                .map(|(name, device)| (name.into(), device.into()))
                .collect(),
        ),
        ..nothing()
    }
}

fn mounts(mounts: &[(&str, &str)]) -> Configured {
    Configured {
        mounts: mounts
            .iter()
            .map(|(point, device)| ConfiguredMount {
                point: (*point).to_owned(),
                device: Some((*device).to_owned()),
                options: Vec::new(),
            })
            .collect(),
        ..Configured::default()
    }
}

fn swaps(devices: &[&str]) -> Configured {
    Configured {
        swaps: devices
            .iter()
            .map(|device| ConfiguredSwap {
                device: (*device).to_owned(),
                real_device: (*device).to_owned(),
                options: Vec::new(),
            })
            .collect(),
        ..Configured::default()
    }
}

fn pci(class: u32, driver: Option<&str>, module: Option<&str>) -> PciDevice {
    PciDevice {
        address: PciAddress {
            domain: 0,
            bus: 0,
            device: 0,
            function: 0,
        },
        vendor: Some(0x14c3),
        device: Some(0x0616),
        class: Some(class),
        driver: driver.map(str::to_owned),
        module: module.map(str::to_owned),
        modalias: None,
    }
}

fn mounted(point: &str, device: &str) -> Mount {
    Mount {
        point: point.into(),
        kind: "ext4".to_owned(),
        device: device.to_owned(),
        is_bind: false,
    }
}

#[test]
fn a_configured_disk_has_to_exist() {
    let facts = links(&[("/dev/disk/by-uuid/aaaa", "/dev/sda1")]);

    let mut configured = mounts(&[
        ("/", "/dev/disk/by-uuid/aaaa"),
        ("/home", "/dev/disk/by-uuid/bbbb"),
        ("/data", "/dev/disk/by-id/usb-1"),
        ("/tmp", "tmpfs"),
        ("/stick", "/dev/disk/by-label/stick"),
    ]);

    configured.mounts[4].options = vec!["nofail".to_owned()];
    configured.swaps = swaps(&["/dev/disk/by-uuid/cccc"]).swaps;

    assert_eq!(
        facts.findings(Some(&configured)),
        [
            Finding::MissingDisk {
                point: "/home".to_owned(),
                device: "/dev/disk/by-uuid/bbbb".to_owned(),
            },
            Finding::MissingSwap {
                device: "/dev/disk/by-uuid/cccc".to_owned(),
            },
        ]
    );

    assert_eq!(nothing().findings(Some(&configured)), []);
    assert_eq!(facts.findings(None), []);
}

#[test]
fn a_mounted_disk_has_to_be_configured() {
    let facts = Facts {
        mounts: Some(vec![
            mounted("/", "/dev/sda1"),
            mounted("/data", "/dev/sda2"),
            mounted("/data", "/dev/sda2"),
            mounted("/run/media/alice/stick", "/dev/sdb1"),
            mounted("/mnt/stick", "/dev/sdc1"),
            mounted("/snap", "/dev/loop0"),
            mounted("/proc", "proc"),
            Mount {
                is_bind: true,
                ..mounted("/etc/nixos", "/dev/sda1")
            },
        ]),
        disks: Some(vec![Disk {
            name: "sdc".to_owned(),
            medium: None,
            trim: false,
            removable: true,
        }]),
        ..nothing()
    };

    assert_eq!(
        facts.findings(Some(&mounts(&[("/", "/dev/disk/by-id/x")]))),
        [Finding::ExtraMount {
            point: "/data".to_owned(),
            device: "/dev/sda2".to_owned(),
        }]
    );
}

#[test]
fn an_active_swap_is_found_by_every_name_of_its_device() {
    let facts = |active: &str| Facts {
        swaps: Some(vec![active.into()]),
        ..links(&[
            ("/dev/disk/by-uuid/aaaa", "/dev/sda3"),
            ("/dev/mapper/swap", "/dev/dm-1"),
        ])
    };

    let cases = [
        ("/dev/sda3", &["/dev/disk/by-uuid/aaaa"][..], false),
        ("/dev/dm-1", &["/dev/mapper/swap"], false),
        ("/swapfile", &["/swapfile"], false),
        ("/dev/zram0", &[], false),
        ("/dev/sda3", &["/dev/pool/swap"], false),
        ("/dev/sda3", &[], true),
        ("/dev/sda3", &["/swapfile"], true),
    ];

    for (active, configured, is_extra) in cases {
        let expected = is_extra.then(|| Finding::ExtraSwap {
            device: active.to_owned(),
        });

        assert_eq!(
            facts(active).findings(Some(&swaps(configured))),
            Vec::from_iter(expected),
            "{active} {configured:?}"
        );
    }
}

#[test]
fn a_storage_module_has_to_be_in_the_initrd() {
    let facts = Facts {
        pci: Some(vec![
            pci(0x01_0802, Some("nvme"), Some("nvme")),
            pci(0x01_0400, Some("vmd"), Some("vmd")),
            pci(0x01_0400, Some("vmd"), Some("vmd")),
            pci(0x0c_0330, Some("xhci_hcd"), Some("xhci_pci")),
            pci(0x01_0601, Some("ahci"), None),
            pci(0x02_8000, Some("iwlwifi"), Some("iwlwifi")),
        ]),
        ..nothing()
    };

    let with = |modules: Option<&[&str]>| Configured {
        initrd_modules: modules.map(|names| names.iter().map(|&name| name.to_owned()).collect()),
        ..Configured::default()
    };

    assert_eq!(
        facts.findings(Some(&with(Some(&["nvme", "xhci-pci"])))),
        [Finding::InitrdModule {
            module: "vmd".to_owned(),
        }]
    );
    assert_eq!(facts.findings(Some(&with(None))), []);
}

#[test]
fn a_device_without_a_driver_is_named_by_kind_and_id() {
    let facts = Facts {
        pci: Some(vec![
            pci(0x02_8000, None, None),
            pci(0x02_0000, Some("r8169"), None),
            pci(0x05_0000, None, None),
        ]),
        ..nothing()
    };

    assert_eq!(
        serde_json::to_value(facts.findings(None)).unwrap(),
        serde_json::json!([{ "key": "no-driver", "kind": "network", "id": "14c3:0616" }])
    );
}
