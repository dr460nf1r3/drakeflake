use serde_json::json;

use super::*;
use crate::staged::ChangeKey;

fn module(text: &str) -> FlakeModule {
    text.parse().unwrap()
}

#[test]
fn a_staged_module_survives_a_restart() {
    let mut changes = StagedChanges::default();
    let managed = ManagedState::default();
    let disko = module("disko:nixosModules:default");
    changes.stage_flake_module(disko.clone(), EntryChange::Add, &managed);

    let saved = json!(changes);
    assert_eq!(
        saved["flake_modules"],
        json!({"disko:nixosModules:default": "Add"})
    );
    assert_eq!(StagedChanges::from(&saved), changes);
    assert_eq!(changes.len(), 1);
    assert!(changes.plan(&managed).flake_modules.contains(&disko));

    let key: ChangeKey = "flake-module:disko:nixosModules:default".parse().unwrap();
    assert_eq!(key, ChangeKey::FlakeModule(disko));
    changes.unstage(&key);
    assert!(changes.is_empty());
}

#[test]
fn a_removed_input_takes_its_staged_modules_along() {
    let mut changes = StagedChanges::default();
    let managed = ManagedState::default();

    for text in ["disko:nixosModules:default", "stylix:nixosModules:stylix"] {
        changes.stage_flake_module(module(text), EntryChange::Add, &managed);
    }

    changes.drop_input("disko");
    let left: Vec<String> = changes
        .flake_modules()
        .keys()
        .map(ToString::to_string)
        .collect();

    assert_eq!(left, ["stylix:nixosModules:stylix"]);
}

#[test]
fn a_change_the_file_has_already_is_no_change() {
    let mut managed = ManagedState::default();
    let disko = module("disko:nixosModules:default");
    managed.flake_modules.insert(disko.clone());

    let mut changes = StagedChanges::default();
    changes.stage_flake_module(disko.clone(), EntryChange::Add, &managed);
    assert!(changes.is_empty());

    changes.stage_flake_module(disko, EntryChange::Remove, &managed);
    assert!(changes.plan(&managed).flake_modules.is_empty());
}
