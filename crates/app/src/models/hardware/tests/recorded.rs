use std::collections::BTreeSet;

use super::*;
use crate::hub::test_support::script_cases;
use crate::models::recorded;

/// One of each, as `findings` gives them.
fn every_finding() -> Value {
    let device = || "/dev/sda1".to_owned();
    let point = || "/data".to_owned();

    json!([
        Finding::NoDriver {
            kind: DeviceKind::Network,
            id: "14c3:0616".to_owned(),
        },
        Finding::MissingDisk {
            point: point(),
            device: device(),
        },
        Finding::MissingSwap { device: device() },
        Finding::ExtraMount {
            point: point(),
            device: device(),
        },
        Finding::ExtraSwap { device: device() },
        Finding::InitrdModule {
            module: "vmd".to_owned(),
        },
    ])
}

#[test]
fn the_model_is_recorded() {
    let mut model = HardwareModel::default();
    model.handle(HardwareMsg::Facts(Some(facts())));

    recorded::check(
        "hardware",
        &[
            ("facts", model.facts()),
            ("facts", Value::Null),
            ("signs", model.signs()),
            ("findings", every_finding()),
        ],
    );
}

#[test]
fn every_finding_has_its_text() {
    let keys: BTreeSet<String> = every_finding()
        .as_array()
        .unwrap()
        .iter()
        .map(|finding| finding["key"].as_str().unwrap().to_owned())
        .collect();

    let texts: BTreeSet<String> = script_cases(include_str!(
        "../../../../../../src/qml/pages/actions/findings.js"
    ))
    .into_iter()
    .map(str::to_owned)
    .collect();

    assert_eq!(texts, keys);
}
