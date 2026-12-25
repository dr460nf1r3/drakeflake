mod customised;
mod more_packages;
mod pinned;
mod settings;
mod specialisations;

use drakeflake_render::OptionName;
use drakeflake_state::{ManagedOption, ManagedState};
use serde_json::{Value, json};

use super::{
    ChangeKey, OptionChange, OptionState, PackageChange, PackageState, StagedChanges,
    UnknownChangeKey,
};

fn managed() -> ManagedState {
    let mut state = ManagedState::default();
    state
        .options
        .insert("a.enable".into(), ManagedOption::typed("boolean", "true"));
    state.packages.insert("git".into());
    state
}

fn stage(
    changes: &mut StagedChanges,
    managed: &ManagedState,
    name: &str,
    input: &str,
) -> Result<bool, String> {
    changes
        .stage_option(
            &name.into(),
            ManagedOption::typed("signed integer", input),
            &Value::Null,
            managed,
        )
        .map(|check| check.is_some())
        .map_err(|error| error.to_string())
}

#[test]
fn plan_applies_staged_changes() {
    let managed = managed();
    let mut changes = StagedChanges::default();
    changes.stage_reset("a.enable".into(), &managed);
    stage(&mut changes, &managed, "b.port", "80").unwrap();
    changes
        .stage_package("git", PackageChange::Remove, &managed)
        .unwrap();
    changes
        .stage_package("pkgs.vim", PackageChange::Add, &managed)
        .unwrap();

    let plan = changes.plan(&managed);
    assert!(!plan.options.contains_key("a.enable"));
    assert_eq!(plan.options["b.port"].input, "80");
    assert!(!plan.packages.contains("git"));
    assert!(plan.packages.contains("vim"));
    assert!(
        managed.packages.contains("git"),
        "the saved state is untouched"
    );
}

#[test]
fn invalid_requests_are_refused_with_their_message() {
    let managed = managed();
    let mut changes = StagedChanges::default();

    assert_eq!(
        stage(&mut changes, &managed, "", "1").unwrap_err(),
        "No option selected"
    );
    let settings = changes
        .stage_option(
            &"b.port".into(),
            ManagedOption::typed("signed integer", "1"),
            &json!({ "priority": 3_i32 }),
            &managed,
        )
        .unwrap_err()
        .to_string();

    assert!(settings.starts_with("Invalid settings"), "{settings}");
    stage(&mut changes, &managed, "b.port", "eighty").unwrap_err();
    changes
        .stage_package("not a package", PackageChange::Add, &managed)
        .unwrap_err();
    assert!(changes.is_empty());
}

#[test]
fn normalize_drops_an_edit_equal_to_the_managed_value() {
    let managed = managed();
    let mut changes = StagedChanges::default();

    let same = changes
        .stage_option(
            &"a.enable".into(),
            ManagedOption::typed("boolean", "true"),
            &Value::Null,
            &managed,
        )
        .unwrap();

    assert_eq!(same, None);
    assert!(changes.is_empty());
    assert_eq!(
        changes.option_state(&"a.enable".into(), &managed),
        OptionState::Managed
    );

    assert!(stage(&mut changes, &managed, "b.port", "1").unwrap());
    assert_eq!(
        changes.option_state(&"b.port".into(), &managed),
        OptionState::Set
    );
}

#[test]
fn normalize_drops_no_ops() {
    let managed = managed();
    let mut changes = StagedChanges::default();
    changes.options.insert(
        "a.enable".into(),
        OptionChange::Set(ManagedOption::typed("boolean", "true")),
    );
    changes
        .options
        .insert("never.managed".into(), OptionChange::Reset);
    changes.packages.insert("git".into(), PackageChange::Add);
    changes
        .packages
        .insert("absent".into(), PackageChange::Remove);

    changes.normalize(&managed);

    assert!(changes.is_empty());
}

#[test]
fn resets_only_stick_to_managed_options() {
    let managed = managed();
    let mut changes = StagedChanges::default();
    stage(&mut changes, &managed, "b.port", "80").unwrap();

    changes.stage_reset("b.port".into(), &managed);
    assert_eq!(
        changes.option_state(&"b.port".into(), &managed),
        OptionState::Untouched
    );
    changes.stage_reset("a.enable".into(), &managed);
    assert_eq!(
        changes.option_state(&"a.enable".into(), &managed),
        OptionState::Reset
    );
    assert_eq!(
        changes
            .current_option(&"a.enable".into(), &managed)
            .map(|option| option.input.as_str()),
        Some("true"),
        "the saved value stays the editor's starting point"
    );
}

#[test]
fn packages_are_staged_and_unstaged() {
    let managed = managed();
    let mut changes = StagedChanges::default();

    changes
        .stage_package("pkgs.vim", PackageChange::Add, &managed)
        .unwrap();
    assert_eq!(
        changes.package_state(&"vim".into(), &managed),
        PackageState::Add
    );
    changes
        .stage_package("git", PackageChange::Add, &managed)
        .unwrap();
    assert_eq!(
        changes.package_state(&"git".into(), &managed),
        PackageState::Managed
    );
    changes
        .stage_package("git", PackageChange::Remove, &managed)
        .unwrap();
    assert_eq!(
        changes.package_state(&"git".into(), &managed),
        PackageState::Remove
    );

    changes.unstage(&"package:vim".parse::<ChangeKey>().unwrap());
    assert_eq!(
        "bogus".parse::<ChangeKey>(),
        Err(UnknownChangeKey("bogus".to_owned()))
    );
    assert_eq!(
        UnknownChangeKey("bogus".to_owned()).to_string(),
        "unknown change key \"bogus\""
    );
    assert_eq!(
        "option:a.\"b.c\""
            .parse::<ChangeKey>()
            .map(|key| key.to_string()),
        Ok("option:a.\"b.c\"".to_owned())
    );
    assert_eq!(
        changes.package_state(&"vim".into(), &managed),
        PackageState::Untouched
    );
    changes.clear();
    assert!(changes.is_empty());
}

#[test]
fn restored_edits_never_replace_current_ones() {
    let managed = managed();
    let mut changes = StagedChanges::default();
    stage(&mut changes, &managed, "b.port", "80").unwrap();

    let mut saved = StagedChanges::default();
    stage(&mut saved, &managed, "b.port", "1").unwrap();
    stage(&mut saved, &managed, "c.port", "2").unwrap();
    saved
        .stage_package("vim", PackageChange::Add, &managed)
        .unwrap();

    let restored = StagedChanges::from(&serde_json::from_str(&saved.to_json()).unwrap());
    assert_eq!(restored, saved);

    let checks = changes.merge(restored);

    assert_eq!(
        changes
            .staged_option(&OptionName::from("b.port"))
            .map(|option| option.input.as_str()),
        Some("80")
    );
    assert_eq!(
        changes
            .staged_option(&OptionName::from("c.port"))
            .map(|option| option.input.as_str()),
        Some("2")
    );
    assert_eq!(
        checks
            .iter()
            .map(|(name, _)| name.option.as_str())
            .collect::<Vec<_>>(),
        ["c.port"],
        "only the entry that was added needs a check"
    );
    assert_eq!(
        changes.package_state(&"vim".into(), &managed),
        PackageState::Add
    );
}

#[test]
fn broken_saved_edits_are_ignored() {
    let cases = [
        json!({}),
        json!({ "options": [1_i32, 2_i32] }),
        json!({ "options": { "a": "Explode" } }),
    ];

    for saved in cases {
        assert!(StagedChanges::from(&saved).is_empty(), "{saved}");
    }
}

#[test]
fn one_broken_entry_keeps_the_good_ones() {
    let managed = managed();
    let mut saved = StagedChanges::default();
    stage(&mut saved, &managed, "b.port", "1").unwrap();
    let mut value: Value = serde_json::from_str(&saved.to_json()).unwrap();
    value["options"]["broken"] = json!("Explode");

    let restored = StagedChanges::from(&value);
    assert!(
        restored
            .staged_option(&OptionName::from("b.port"))
            .is_some(),
        "{value}"
    );
    assert_eq!(restored.options().len(), 1, "{value}");
}

#[test]
fn saving_and_loading_round_trips_and_empty_removes_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested/staged.json");
    assert_eq!(StagedChanges::load(&path).unwrap(), None);

    let managed = managed();
    let mut changes = StagedChanges::default();
    stage(&mut changes, &managed, "b.port", "80").unwrap();
    changes.save(&path).unwrap();
    assert_eq!(StagedChanges::load(&path).unwrap(), Some(changes));

    StagedChanges::default().save(&path).unwrap();
    assert!(!path.exists());
    StagedChanges::default().save(&path).unwrap();

    std::fs::write(&path, "not json").unwrap();
    StagedChanges::load(&path).unwrap_err();
}

#[test]
fn saved_changes_keep_their_variant_names() {
    let mut changes = StagedChanges::default();
    changes
        .options
        .insert("a.enable".into(), OptionChange::Reset);
    changes.packages.insert("git".into(), PackageChange::Add);

    let json = changes.to_json();

    assert!(json.contains("\"a.enable\":\"Reset\""), "{json}");
    assert!(json.contains("\"git\":\"Add\""), "{json}");

    let old = serde_json::json!({
        "options": { "b": { "Set": ManagedOption::typed("boolean", "true") } },
        "packages": { "vim": "Remove", "odd": "Reset" },
    });

    let restored = StagedChanges::from(&old);

    assert!(matches!(
        restored.options.get("b"),
        Some(OptionChange::Set(_))
    ));
    assert_eq!(restored.packages.len(), 1, "a package cannot be reset");
}

#[cfg(unix)]
#[test]
fn staged_key_survives_symlinked_flakes() {
    let flake = tempfile::tempdir().unwrap();
    let link = flake.path().join("link");
    std::os::unix::fs::symlink(flake.path(), &link).unwrap();

    let plain = super::staged_key(flake.path().to_str().unwrap(), "host");
    let linked = super::staged_key(link.to_str().unwrap(), "host");
    assert_eq!(plain, linked);
    assert_ne!(plain, super::staged_key("/nonexistent-dir-xyz", "host"));
}

#[test]
fn a_restored_value_that_cannot_be_rendered_has_nothing_to_check() {
    let managed = managed();
    let mut saved = StagedChanges::default();
    stage(&mut saved, &managed, "c.port", "2").unwrap();

    let json = saved
        .to_json()
        .replace(r#""input":"2""#, r#""input":"two""#);

    let restored = StagedChanges::from(&serde_json::from_str(&json).unwrap());
    let checks = StagedChanges::default().merge(restored);

    assert_eq!(checks.len(), 1);
    assert_eq!(
        checks
            .first()
            .and_then(|(_, needed)| needed.nix_value.as_deref()),
        None
    );
}
