use drakeflake_hardware::{Cpu, Machine};
use drakeflake_pins::Module;

use super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = PinsModel::default();
    assert_eq!(model.modules(), Value::Null);

    model.found = Some(found());
    model.modules = Some((
        found().pin,
        vec![Module {
            name: "common-cpu-amd".to_owned(),
            path: "common/cpu/amd".parse().unwrap(),
        }],
    ));
    model.hardware = Some(Hardware {
        machine: Machine {
            vendor: "Example".to_owned(),
            model: "Desk".to_owned(),
            board: "Board".to_owned(),
            cpu: Some(Cpu::Amd),
        },
        wants_module: true,
    });

    check(
        &mut model,
        vec![(
            Origin::Channel("nixos-unstable".parse().unwrap()),
            Ok(REV.parse().unwrap()),
        )],
    );

    recorded::check(
        "pins",
        &[
            ("found", model.found()),
            ("found", Value::Null),
            ("newest", model.newest()),
            ("hardware", model.hardware()),
            ("hardware", Value::Null),
            ("modules", model.modules()),
            ("modules", Value::Null),
        ],
    );
}
