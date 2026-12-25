use super::model_with_managed;
use crate::hub::ChangesMsg;

const MODULE: &str = "sops-nix:nixosModules:sops";

#[test]
fn modules_of_a_new_input_are_staged_and_can_be_removed_later() {
    let mut model = model_with_managed();
    model.handle(ChangesMsg::FlakeModules(vec![MODULE.parse().unwrap()]));
    assert!(
        model
            .plan()
            .flake_modules
            .contains(&MODULE.parse().unwrap())
    );

    model.managed.flake_modules.insert(MODULE.parse().unwrap());
    model.stage_flake_module_removal(MODULE.to_owned());
    assert!(model.plan().flake_modules.is_empty());

    model.stage_flake_module_removal("no module".to_owned());
    assert_eq!(model.row_count(), 1_i32);
}

#[test]
fn a_removed_input_takes_its_staged_modules_along() {
    let mut model = model_with_managed();
    model.handle(ChangesMsg::FlakeModules(vec![
        MODULE.parse().unwrap(),
        "disko:nixosModules:disko".parse().unwrap(),
    ]));

    model.handle(ChangesMsg::InputRemoved("sops-nix".to_owned()));

    let left = model.plan().flake_modules;
    assert_eq!(left, ["disko:nixosModules:disko".parse().unwrap()].into());
}
