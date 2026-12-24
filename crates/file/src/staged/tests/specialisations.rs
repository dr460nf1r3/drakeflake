use drakeflake_render::SpecialisationName;
use serde_json::Value;

use super::super::{ChangeKey, OptionState, PackageChange, StagedChanges, UnknownChangeKey};
use super::{managed, stage};

#[test]
fn a_specialisation_holds_its_own_changes() {
    let gaming: SpecialisationName = "gaming".parse().unwrap();
    let scope = Some(&gaming);
    let managed = managed();
    let mut changes = StagedChanges::default();

    stage(changes.of_mut(scope), managed.of(scope), "a.enable", "1").unwrap();
    changes
        .of_mut(scope)
        .stage_package("git", PackageChange::Add, managed.of(scope))
        .unwrap();

    assert_eq!(
        changes.len(),
        2,
        "git of the configuration is another entry"
    );
    assert_eq!(
        changes.option_state(&"a.enable".into(), &managed),
        OptionState::Managed
    );

    let plan = changes.plan(&managed);
    assert_eq!(plan.options, managed.options);
    assert_eq!(plan.of(scope).options["a.enable"].input, "1");
    assert_eq!((plan.option_count(), plan.package_count()), (2, 2));

    let saved: Value = serde_json::from_str(&changes.to_json()).unwrap();
    assert_eq!(StagedChanges::from(&saved), changes);

    let mut restored = StagedChanges::default();
    let checks = restored.merge(changes.clone(), &managed);
    assert_eq!(
        checks.first().map(|(setting, _)| setting.to_string()),
        Some("specialisation.gaming.configuration.a.enable".to_owned())
    );
    assert_eq!(restored, changes);

    changes.normalize(&plan);
    assert!(changes.is_empty(), "the file holds all of it now");

    changes
        .of_mut(scope)
        .stage_reset("a.enable".into(), plan.of(scope));
    changes
        .of_mut(scope)
        .stage_package("git", PackageChange::Remove, plan.of(scope))
        .unwrap();
    assert_eq!(changes.plan(&plan), managed, "an empty specialisation goes");
}

#[test]
fn a_change_of_a_specialisation_is_unstaged_by_its_key() {
    let managed = managed();
    let mut changes = StagedChanges::default();
    let gaming = "gaming".parse().unwrap();
    stage(&mut changes, &managed, "b.port", "80").unwrap();
    stage(changes.of_mut(Some(&gaming)), &managed, "b.port", "81").unwrap();

    let key = "specialisation:gaming:option:b.port";
    let parsed: ChangeKey = key.parse().unwrap();
    assert_eq!(parsed.to_string(), key);

    changes.unstage(&parsed);
    changes.normalize(&managed);
    assert_eq!(changes.len(), 1);
    assert_eq!(changes.staged_option(&"b.port".into()).unwrap().input, "80");

    for unknown in ["specialisation:gaming", "specialisation:a/b:option:x"] {
        assert_eq!(
            unknown.parse::<ChangeKey>(),
            Err(UnknownChangeKey(unknown.to_owned()))
        );
    }
}
