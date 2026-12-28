mod caches;
mod customised;
mod drafts;
mod flake_modules;
mod priorities;
mod recipes;
mod recorded;
mod sources;
mod staging;
mod starts;
mod typed;
mod undo;
mod users;

use drakeflake_file::SettingName;
use drakeflake_flake::TypeCheck;
use drakeflake_render::OptionName;
use drakeflake_state::ManagedOption;
use serde_json::Value;

use super::check::{Check, CheckState};
use super::{ChangeModel, ManagedRead};
use crate::hub::persistence::PersistenceMsg;

fn model_with_managed() -> ChangeModel {
    let mut model = ChangeModel {
        managed_read: ManagedRead::Done,
        ..ChangeModel::default()
    };

    model
        .managed
        .options
        .insert("a.enable".into(), ManagedOption::typed("boolean", "true"));
    model.managed.packages.insert("git".into());
    model
}

fn setting(option: &str) -> SettingName {
    OptionName::from(option).into()
}

fn check(input: &str) -> Check {
    Check {
        input: input.to_owned(),
        state: CheckState::Pending,
        explained: None,
    }
}

#[test]
fn the_plan_is_what_the_slot_hands_to_apply() {
    let mut model = model_with_managed();
    model.stage_reset("a.enable".into());
    model.stage_package("vim".into(), true);

    let plan = model.plan();
    assert!(!plan.options.contains_key("a.enable"));
    assert!(plan.packages.contains("vim"));

    assert_eq!(*model.hub.staged_plan(), plan);

    let posted = model.hub.mail().persistence.take();
    let Some(PersistenceMsg::Changes { saved, plan: shown }) = posted.last() else {
        panic!("the Impermanence page got no changes");
    };

    assert_eq!(**saved, model.managed);
    assert_eq!(**shown, plan);
}

#[test]
fn a_rename_keeps_the_value_and_drops_the_old_name() {
    let mut model = model_with_managed();
    let old = model.managed.options["a.enable"].clone();

    assert_eq!(model.stage_rename("a.enable".into(), "z.enable".into()), "");

    let plan = model.plan();
    assert!(!plan.options.contains_key("a.enable"));
    assert_eq!(plan.options["z.enable"], old);
    assert_ne!(model.stage_rename("not.here".into(), "z.enable".into()), "");
}

#[test]
fn rows_show_the_settings() {
    let mut model = model_with_managed();
    model.stage_setting(
        "b.ports".into(),
        "list of string".into(),
        "[ \"x\" ]".into(),
        serde_json::json!({ "priority": "before", "mode": "expression", "host": "box" }),
    );
    let rows = model.build_rows();
    let row = rows.first().unwrap();
    assert_eq!(
        (row.priority.as_str(), row.mode.as_str(), row.host.as_str()),
        ("before", "expression", "box")
    );
    let settings = model.staged_settings("b.ports".into());
    assert_eq!(settings["effectivePriority"], "before");
    assert_eq!(model.staged_settings("none".into()), serde_json::json!({}));

    let choices = model.priority_choices(
        "list of string".into(),
        String::new(),
        "typed".into(),
        String::new(),
    );

    assert_eq!(choices["implicit"], "merge");
    assert_eq!(choices["choices"][1], "before");

    let unknown = model.priority_choices(
        "list of string".into(),
        String::new(),
        "weird".into(),
        String::new(),
    );

    assert_eq!(unknown, choices, "an unknown mode offers the typed choices");
}

#[test]
fn check_states() {
    assert_eq!(CheckState::Pending.to_string(), "pending");
    assert!(CheckState::Pending.blocks());
    assert!(!CheckState::Done(TypeCheck::Valid).blocks());
    assert!(!CheckState::Done(TypeCheck::Unknown).blocks());
    assert!(CheckState::Done(TypeCheck::Invalid("boolean".into())).blocks());
    assert_eq!(
        CheckState::Done(TypeCheck::Invalid("boolean".into())).message(),
        "Not a valid boolean"
    );
    assert_eq!(
        CheckState::Done(TypeCheck::Invalid(
            "string matching the pattern ^$|^[[:alnum:]]+".into()
        ))
        .message(),
        "This value does not have the expected form\nExpected pattern: ^$|^[[:alnum:]]+"
    );
    assert!(CheckState::Error("boom".into()).blocks());
}

#[test]
fn stale_checks_are_dropped_by_normalize() {
    let mut model = model_with_managed();
    model.stage_setting(
        "b.port".into(),
        "signed integer".into(),
        "80".into(),
        Value::Null,
    );
    model.checks.insert(setting("b.port"), check("70"));
    model.checks.insert(setting("gone"), check("1"));

    model.normalize();

    assert_eq!(model.checks, std::collections::HashMap::default());
}

#[test]
fn a_managed_row_says_that_its_removal_is_staged() {
    let mut model = model_with_managed();
    model.stage_package_in("git".to_owned(), false, String::new());

    let removed = |changes: &ChangeModel| -> Vec<(Value, Value)> {
        let rows = changes.managed_list();
        rows.as_array()
            .unwrap()
            .iter()
            .map(|row| (row["name"].clone(), row["removed"].clone()))
            .collect()
    };

    assert_eq!(
        removed(&model),
        [
            ("a.enable".into(), false.into()),
            ("git".into(), true.into())
        ]
    );

    model.unstage("package:git".to_owned());
    assert_eq!(removed(&model)[1], ("git".into(), false.into()));
}

#[test]
fn managed_rows_name_their_specialisation() {
    let mut model = model_with_managed();
    let inner = model.managed.clone();
    model
        .managed
        .specialisations
        .insert("gaming".parse().unwrap(), inner);

    let rows = |specialisation: &str| {
        [("option", "a.enable", "true"), ("package", "git", "")].map(|(kind, name, value)| {
            serde_json::json!({
                "kind": kind,
                "name": name,
                "value": value,
                "specialisation": specialisation,
                "place": specialisation,
                "adds": false,
                "removed": false,
            })
        })
    };

    assert_eq!(
        model.managed_list(),
        Value::from([rows(""), rows("gaming")].concat())
    );
    assert_eq!(model.managed_count(), 4_i32);
}
