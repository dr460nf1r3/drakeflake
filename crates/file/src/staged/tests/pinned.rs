use drakeflake_state::{ManagedState, Origin, Pin, PinnedPackage};
use serde_json::json;

use super::managed;
use crate::staged::{ChangeKey, PackageChange, PackageState, StagedChanges};

fn pin(digit: char) -> Pin {
    Pin {
        rev: digit.to_string().repeat(40).parse().unwrap(),
        hash: format!("sha256-{}=", digit.to_string().repeat(43))
            .parse()
            .unwrap(),
        date: 1,
    }
}

fn unstable() -> Origin {
    "channel:nixos-unstable".parse().unwrap()
}

fn take(changes: &mut StagedChanges, attr: &str, digit: char, managed: &ManagedState) {
    changes
        .stage_pinned(
            attr,
            PinnedPackage::new(unstable(), ""),
            pin(digit),
            managed,
        )
        .unwrap();
}

/// `git` comes from a channel.
fn pinned() -> ManagedState {
    let managed = managed();
    let mut changes = StagedChanges::default();
    take(&mut changes, "git", 'a', &managed);
    changes.plan(&managed)
}

#[test]
fn a_package_has_one_source_at_a_time() {
    let managed = pinned();
    assert!(!managed.packages.contains("git"));
    assert!(managed.sources.contains_key(&unstable()));

    let mut changes = StagedChanges::default();
    assert_eq!(
        changes.package_state(&"git".into(), &managed),
        PackageState::Managed
    );
    changes
        .stage_package("git", PackageChange::Add, &managed)
        .unwrap();

    let plan = changes.plan(&managed);
    assert!(plan.packages.contains("git"));
    assert!(plan.pinned.is_empty());
    assert!(plan.sources.is_empty(), "an unused source goes");

    changes.unstage(&"package:git".parse::<ChangeKey>().unwrap());
    assert_eq!(changes.plan(&managed), managed);
}

#[test]
fn a_second_package_keeps_the_revision_until_an_update() {
    let managed = pinned();
    let mut changes = StagedChanges::default();
    take(&mut changes, "jq", 'b', &managed);
    assert_eq!(changes.plan(&managed).sources[&unstable()], pin('a'));
    assert!(changes.sources().is_empty());

    changes.stage_update(unstable(), pin('b'), &managed);
    assert_eq!(changes.plan(&managed).sources[&unstable()], pin('b'));

    changes.stage_update(unstable(), pin('a'), &managed);
    assert!(changes.sources().is_empty(), "back to the saved revision");
}

#[test]
fn an_undone_package_takes_its_source_along() {
    let managed = managed();
    let mut changes = StagedChanges::default();
    take(&mut changes, "jq", 'a', &managed);

    changes.unstage(&"package:jq".parse::<ChangeKey>().unwrap());
    changes.normalize(&managed);

    assert!(changes.is_empty());
}

#[test]
fn a_refused_package_leaves_no_source() {
    let managed = managed();
    let mut changes = StagedChanges::default();

    changes
        .stage_pinned(
            "a b",
            PinnedPackage::new(unstable(), ""),
            pin('a'),
            &managed,
        )
        .unwrap_err();

    assert!(changes.is_empty());
}

#[test]
fn modules_are_staged_with_their_source_and_kept_on_disk() {
    let managed = managed();
    let path: drakeflake_state::ModulePath = "lenovo/thinkpad/x1".parse().unwrap();
    let mut changes = StagedChanges::default();
    changes.stage_module(path.clone(), pin('c'), &managed);
    take(&mut changes, "jq", 'a', &managed);

    let restored = StagedChanges::from(&serde_json::from_str(&changes.to_json()).unwrap());
    assert_eq!(restored, changes);

    let applied = changes.plan(&managed);
    assert!(applied.modules.contains(&path));

    let mut removal = StagedChanges::default();
    removal.stage_module_removal(path, &applied);
    assert!(
        !removal
            .plan(&applied)
            .sources
            .contains_key(&Origin::Hardware)
    );

    let hostile = json!({"modules": {"../../etc": "Add"}});
    assert!(StagedChanges::from(&hostile).is_empty());
}

#[test]
fn a_specialisation_leaves_the_sources_alone() {
    let managed = pinned();
    let gaming = "gaming".parse().unwrap();
    let mut changes = StagedChanges::default();
    changes
        .of_mut(Some(&gaming))
        .stage_package("git", PackageChange::Add, managed.of(Some(&gaming)))
        .unwrap();
    changes.normalize(&managed);

    let plan = changes.plan(&managed);
    assert_eq!(
        (&plan.pinned, &plan.sources),
        (&managed.pinned, &managed.sources)
    );
    let inner = &plan.specialisations[&gaming];
    assert!(inner.packages.contains("git"));
    assert!(inner.pinned.is_empty() && inner.sources.is_empty());

    let restored = StagedChanges::from(&serde_json::from_str(&changes.to_json()).unwrap());
    assert_eq!(restored, changes);
}
