use drakeflake_state::{Argument, CustomScope, Customisation, ManagedState};
use serde_json::json;

use crate::staged::{ChangeKey, PackageChange, PackageState, StagedChanges};

fn custom(scope: CustomScope) -> Customisation {
    Customisation {
        scope,
        arguments: [("withX".parse().unwrap(), Argument::Switch(true))].into(),
        ..Customisation::default()
    }
}

fn staged(scope: CustomScope, managed: &ManagedState) -> StagedChanges {
    let mut changes = StagedChanges::default();
    changes
        .stage_customised(&"git".into(), custom(scope), managed)
        .unwrap();
    changes
}

fn installing_git() -> ManagedState {
    ManagedState {
        packages: ["git".into()].into(),
        ..ManagedState::default()
    }
}

#[test]
fn a_customised_package_is_installed_once() {
    let managed = installing_git();
    let changes = staged(CustomScope::Package, &managed);
    let plan = changes.plan(&managed);

    assert!(plan.packages.is_empty());
    assert_eq!(plan.package_count(), 1);
    assert_eq!(
        changes.package_state(&"git".into(), &managed),
        PackageState::Managed
    );

    let everywhere = staged(CustomScope::Overlay, &managed).plan(&managed);
    assert!(everywhere.packages.contains("git"));
}

#[test]
fn the_package_stays_when_its_changes_go() {
    let managed = staged(CustomScope::Package, &installing_git()).plan(&installing_git());
    let mut changes = StagedChanges::default();

    changes
        .stage_customised(&"git".into(), Customisation::default(), &managed)
        .unwrap();
    assert_eq!(changes.plan(&managed), installing_git());

    changes
        .stage_customised(&"git".into(), custom(CustomScope::Overlay), &managed)
        .unwrap();
    assert!(changes.plan(&managed).packages.contains("git"));

    changes
        .stage_customised(&"git".into(), custom(CustomScope::Package), &managed)
        .unwrap();
    assert!(changes.is_empty(), "nothing differs from the file");
}

#[test]
fn removing_the_package_removes_its_changes() {
    let managed = staged(CustomScope::Package, &installing_git()).plan(&installing_git());
    let mut changes = StagedChanges::default();

    changes
        .stage_package("git", PackageChange::Remove, &managed)
        .unwrap();
    assert!(changes.plan(&managed).is_empty());

    changes.unstage(&"package:git".parse::<ChangeKey>().unwrap());
    assert_eq!(changes.plan(&managed), managed);
}

#[test]
fn a_package_stays_added_when_its_changes_move_into_an_overlay() {
    let nothing = ManagedState::default();
    let mut changes = staged(CustomScope::Package, &nothing);
    assert_eq!(
        changes.package_state(&"git".into(), &nothing),
        PackageState::Add
    );

    changes
        .stage_customised(&"git".into(), custom(CustomScope::Overlay), &nothing)
        .unwrap();

    let plan = changes.plan(&nothing);
    assert!(plan.packages.contains("git"));
    assert_eq!(plan.customised["git"].scope, CustomScope::Overlay);
}

#[test]
fn staged_customisations_survive_a_restart() {
    let managed = installing_git();
    let changes = staged(CustomScope::Overlay, &managed);
    let restored = StagedChanges::from(&json!(changes));
    assert_eq!(restored, changes);

    let mut merged = StagedChanges::default();
    merged.merge(restored);
    assert_eq!(merged, changes);

    let key: ChangeKey = "custom:git".parse().unwrap();
    assert_eq!(key.to_string(), "custom:git");
    merged.unstage(&key);
    assert!(merged.is_empty());
}

#[test]
fn an_added_package_keeps_its_overlay_after_a_restart() {
    let nothing = ManagedState::default();
    let mut changes = StagedChanges::default();
    changes
        .stage_package("git", PackageChange::Add, &nothing)
        .unwrap();
    let plain = changes.clone();
    changes
        .stage_customised(&"git".into(), custom(CustomScope::Overlay), &nothing)
        .unwrap();

    let mut merged = StagedChanges::default();
    merged.merge(changes.clone());
    assert_eq!(merged, changes);

    let mut newer = plain.clone();
    newer.merge(changes);
    assert_eq!(newer, plain, "the newer choice has no customisation");
}
