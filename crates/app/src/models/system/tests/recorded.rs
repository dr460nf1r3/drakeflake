use super::*;
use crate::hub::{Capabilities, Warning, WarningId};
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = SystemModel::default();

    model.handle(SystemMsg::Target(TargetInfo {
        generation: LoadGeneration::default(),
        flake: "/flake".to_owned(),
        host: "alpha".into(),
        hosts: vec![host("alpha")],
        ..TargetInfo::default()
    }));
    model.handle(SystemMsg::HomeUsers {
        users: vec![UserName::from("alice")],
        selected: None,
        error: None,
    });

    model.handle(SystemMsg::Warnings(vec![Warning {
        id: WarningId::NotImported,
        text: "drakeflake.nix is not imported".to_owned(),
    }]));

    // Those of the model name the system that runs the test.
    let capabilities = Capabilities::of(SystemKind::NixOs, SystemKind::NixOs);

    recorded::check(
        "system",
        &[
            ("hosts", model.hosts()),
            ("capabilities", capabilities.into()),
            ("warnings", model.warnings()),
            ("home_users", model.home_users()),
        ],
    );
}
