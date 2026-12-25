use drakeflake_render::OptionName;
use drakeflake_state::ManagedOption;
use serde_json::{Value, json};

use super::{Risk, risk};
use crate::hub::test_support::{hub_with, local_target};
use crate::models::changes::{ChangeModel, ManagedRead};

fn model(options: &[&str]) -> ChangeModel {
    let mut model = ChangeModel {
        managed_read: ManagedRead::Done,
        ..ChangeModel::default()
    };

    for name in options {
        model
            .managed
            .options
            .insert((*name).into(), ManagedOption::typed("string", "\"x\""));
    }

    model
}

fn stage(model: &mut ChangeModel, name: &str, specialisation: &str) {
    let error = model.stage_setting(
        name.to_owned(),
        "string".to_owned(),
        "x".to_owned(),
        json!({ "specialisation": specialisation }),
    );

    assert_eq!(error, "", "{name}");
}

#[test]
fn an_empty_entry_never_gets_a_priority() {
    let dir = tempfile::tempdir().unwrap();

    for specialisation in ["", "travel"] {
        let mut model = model(&[]);
        model.hub = hub_with(Some(local_target(dir.path())));

        let error = model.stage_entry(
            "users.users.alice".into(),
            String::new(),
            specialisation.into(),
        );

        assert_eq!(error, "");

        let rendered = model.preview();
        assert!(
            rendered.contains("users.users.alice = ({ });"),
            "{rendered}"
        );

        for wrapper in ["mkOverride", "mkForce", "mkDefault"] {
            assert!(!rendered.contains(wrapper), "{wrapper} in {rendered}");
        }
    }
}

#[test]
fn entries_are_grouped_from_saved_and_staged_options() {
    let mut model = model(&[
        "users.users.bob.shell",
        "users.users.bob.home",
        "users.usersExtra.x",
    ]);

    stage(&mut model, "users.users.\"a.b\".shell", "");
    model.stage_reset("users.users.bob.home".into());

    let row = |option: &str, label: &str, managed: bool| {
        json!({
            "option": option,
            "label": label,
            "managed": managed,
            "staged": !managed,
            "removed": managed,
            "risk": "none",
        })
    };

    assert_eq!(
        model.entries("users.users".into()),
        json!([
            row("users.users.\"a.b\"", "a.b", false),
            row("users.users.bob", "bob", true),
        ])
    );
}

#[test]
fn a_removal_takes_every_option_of_the_entry_and_can_be_taken_back() {
    let mut model = model(&[
        "users.users.bob",
        "users.users.bob.shell",
        "users.users.bobby.shell",
    ]);

    stage(&mut model, "users.users.bob.home", "");
    stage(&mut model, "users.users.bob.home", "travel");

    let staged = |changes: &ChangeModel, scope: &str| {
        changes.entry_options("users.users.bob".into(), scope.into())
    };

    assert_eq!(staged(&model, "travel"), json!(["users.users.bob.home"]));

    model.remove_entry("users.users.bob".into());

    let plan = model.plan();
    let left: Vec<&str> = plan.options.keys().map(OptionName::as_str).collect();
    assert_eq!(left, ["users.users.bobby.shell"]);
    assert_eq!(staged(&model, "travel"), Value::Array(Vec::new()));

    model.unstage_entry("users.users.bob".into());
    assert_eq!(model.plan(), model.managed);
}

#[test]
fn removals_that_lock_the_user_out_are_marked() {
    let cases = [
        ("users.users", "alice", Risk::User),
        ("users.users", "bob", Risk::None),
        ("users.groups", "alice", Risk::None),
        ("fileSystems", "/", Risk::Mount),
        ("fileSystems", "/boot", Risk::Mount),
        ("fileSystems", "/home", Risk::None),
    ];

    for (parent, label, expected) in cases {
        assert_eq!(risk(parent, label, Some("alice")), expected, "{label}");
    }
}
