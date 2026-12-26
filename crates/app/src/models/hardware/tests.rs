mod recorded;

use std::path::Path;

use drakeflake_flake::FlakeError;
use drakeflake_hardware::{ConfiguredMount, DeviceKind, Disk, Finding, Machine, PciAddress};

use super::*;
use crate::hub::Unanswered;

fn facts() -> Box<Facts> {
    Box::new(Facts {
        machine: Machine {
            vendor: "Example".to_owned(),
            model: "Book".to_owned(),
            board: String::new(),
            cpu: Some(Cpu::Amd),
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
            device: Some(0x2520),
            class: Some(0x03_0000),
            driver: None,
            module: None,
            modalias: None,
        }]),
        disks: Some(vec![
            Disk {
                name: "nvme0n1".to_owned(),
                medium: Some(Medium::Solid),
                trim: true,
                removable: false,
            },
            Disk {
                name: "sda".to_owned(),
                medium: None,
                trim: false,
                removable: true,
            },
        ]),
        disk_links: Some([("/dev/disk/by-uuid/aaaa".into(), "/dev/nvme0n1p1".into())].into()),
        swaps: Some(vec!["/dev/nvme0n1p2".into()]),
        batteries: Some(vec!["BAT0".to_owned()]),
        ..Facts::read(Path::new("/nonexistent"))
    })
}

fn configured() -> Configured {
    Configured {
        mounts: vec![ConfiguredMount {
            point: "/".to_owned(),
            device: Some("/dev/disk/by-uuid/bbbb".to_owned()),
            options: Vec::new(),
        }],
        ..Configured::default()
    }
}

fn answer(model: &mut HardwareModel, result: Result<Option<Configured>, Unanswered<FlakeError>>) {
    let reply = model.request.pretend((), result);
    model.handle(HardwareMsg::Compared(reply));
}

#[test]
fn the_facts_show_before_the_configuration_is_evaluated() {
    let mut model = HardwareModel::default();
    model.handle(HardwareMsg::Facts(Some(facts())));

    assert_eq!(model.facts()["name"], "Example Book");
    assert_eq!(model.facts()["graphics"][0]["address"], "0000:01:00.0");
    assert_eq!(model.facts()["disks"].as_array().unwrap().len(), 1);
    assert_eq!(
        model.findings(),
        json!([{ "key": "no-driver", "kind": "graphics", "id": "10de:2520" }])
    );

    answer(&mut model, Ok(Some(configured())));

    let keys: Vec<Value> = model
        .findings()
        .as_array()
        .unwrap()
        .iter()
        .map(|finding| finding["key"].clone())
        .collect();

    assert_eq!(keys, ["no-driver", "missing-disk", "extra-swap"]);
}

#[test]
fn a_failed_evaluation_keeps_the_facts() {
    let mut model = HardwareModel::default();
    model.handle(HardwareMsg::Facts(Some(facts())));
    answer(&mut model, Err(Unanswered::Crashed));

    assert_ne!(model.error(), "");
    assert_ne!(model.signs(), json!([]));
}

#[test]
fn another_flake_starts_empty() {
    let mut model = HardwareModel::default();
    model.handle(HardwareMsg::Facts(Some(facts())));
    answer(&mut model, Ok(Some(configured())));
    model.handle(HardwareMsg::Reset);

    assert_eq!(model.facts(), Value::Null);
    assert_eq!(model.signs(), json!([]));
    assert_eq!(model.findings(), json!([]));
}
