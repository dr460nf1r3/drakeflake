use drakeflake_file::SettingName;
use drakeflake_flake::TypeCheck;
use drakeflake_state::{InputMode, ManagedOption, ManagedState};
use serde_json::{Value, json};

use super::{model_with_managed, setting};
use crate::hub::{ChangesMsg, HubError, ManagedError, Staged};
use crate::models::changes::ChangeModel;

fn stage(model: &mut ChangeModel, name: &str, input: &str, settings: Value) -> String {
    model.stage_setting(
        name.to_owned(),
        "signed integer".to_owned(),
        input.to_owned(),
        settings,
    )
}

fn status(model: &ChangeModel, name: &str) -> String {
    model.check_status(name.to_owned())
}

fn answer(model: &mut ChangeModel, name: &str, input: &str, result: Result<TypeCheck, &str>) {
    let result = result.map_err(str::to_owned);
    model.on_checked(setting(name), input.to_owned(), result, None);
}

#[test]
fn a_staged_value_is_type_checked_once_per_input() {
    let mut model = model_with_managed();

    assert_eq!(stage(&mut model, "b.port", "80", Value::Null), "");
    assert_eq!(model.option_state("b.port".to_owned()), "set");
    assert_eq!(status(&model, "b.port"), "pending");

    answer(&mut model, "b.port", "typed:80", Ok(TypeCheck::Valid));
    assert_eq!(status(&model, "b.port"), "ok");

    assert_eq!(
        stage(&mut model, "b.port", "80", json!({ "priority": "force" })),
        ""
    );
    assert_eq!(status(&model, "b.port"), "ok");

    assert_eq!(stage(&mut model, "b.port", "81", Value::Null), "");
    assert_eq!(status(&model, "b.port"), "pending");
    assert_eq!(model.staged_input("b.port".to_owned()), "81");
}

#[test]
fn values_that_change_nothing_or_are_invalid_are_not_staged() {
    let mut model = model_with_managed();
    let same = model.stage_setting(
        "a.enable".to_owned(),
        "boolean".to_owned(),
        "true".to_owned(),
        Value::Null,
    );

    assert_eq!(same, "");
    assert_eq!(model.option_state("a.enable".to_owned()), "managed");
    assert_eq!(status(&model, "a.enable"), "");

    assert_eq!(
        stage(&mut model, "", "1", Value::Null),
        "No option selected"
    );
    let settings = stage(&mut model, "b.port", "1", json!({ "priority": 3_i32 }));
    assert!(settings.starts_with("Invalid settings"), "{settings}");
    assert_ne!(stage(&mut model, "b.port", "eighty", Value::Null), "");
    assert_eq!(model.option_state("b.port".to_owned()), "");
    assert_eq!(model.row_count(), 0_i32);
}

#[test]
fn checks_of_older_inputs_are_discarded() {
    let mut model = model_with_managed();
    stage(&mut model, "b.port", "80", Value::Null);
    stage(&mut model, "c.port", "1", Value::Null);

    answer(&mut model, "b.port", "typed:79", Ok(TypeCheck::Valid));
    answer(&mut model, "gone", "typed:1", Ok(TypeCheck::Valid));
    assert_eq!(
        (model.checks_pending(), model.checks_failed()),
        (2_i32, 0_i32)
    );

    answer(&mut model, "c.port", "typed:1", Err("eval broke"));
    assert_eq!(status(&model, "c.port"), "failed");
    assert_eq!(model.check_message("c.port".to_owned()), "eval broke");
    assert_eq!(
        (model.checks_pending(), model.checks_failed()),
        (1_i32, 1_i32)
    );
}

#[test]
fn packages_are_staged_and_unstaged() {
    let mut model = model_with_managed();
    let state = |changes: &ChangeModel, attr: &str| changes.package_state(attr.to_owned());

    assert_eq!(model.stage_package("pkgs.vim".to_owned(), true), "");
    assert_eq!(state(&model, "vim"), "add");
    assert_eq!(model.stage_package("git".to_owned(), true), "");
    assert_eq!(state(&model, "git"), "managed");
    model.stage_package("git".to_owned(), false);
    assert_eq!(state(&model, "git"), "remove");
    assert_ne!(model.stage_package("not a package".to_owned(), true), "");

    stage(&mut model, "b.port", "80", Value::Null);
    assert_eq!(model.row_count(), 3_i32);
    model.unstage("package:vim".to_owned());
    model.unstage("option:b.port".to_owned());
    model.unstage("bogus".to_owned());
    assert_eq!(state(&model, "vim"), "");
    assert_eq!(model.option_state("b.port".to_owned()), "");
    assert_eq!(model.row_count(), 1_i32);

    model.clear();
    assert_eq!(
        (model.row_count(), state(&model, "git")),
        (0_i32, "managed".to_owned())
    );
}

#[test]
fn an_undone_clear_keeps_what_was_staged_since() {
    let mut model = model_with_managed();
    stage(&mut model, "b.port", "80", Value::Null);
    stage(&mut model, "c.port", "81", Value::Null);
    model.clear();
    stage(&mut model, "b.port", "90", Value::Null);

    model.restore_cleared();
    assert_eq!(model.staged_input("b.port".to_owned()), "90");
    assert_eq!(model.staged_input("c.port".to_owned()), "81");

    model.unstage("option:c.port".to_owned());
    model.restore_cleared();
    assert_eq!(model.option_state("c.port".to_owned()), "");
}

#[test]
fn another_system_ends_the_undo() {
    let mut model = model_with_managed();
    stage(&mut model, "b.port", "80", Value::Null);
    model.clear();

    model.handle(ChangesMsg::Reset(Staged::Drop));
    model.restore_cleared();

    assert_eq!(model.row_count(), 0_i32);
}

#[test]
fn resets_only_stick_to_managed_options() {
    let mut model = model_with_managed();
    stage(&mut model, "b.port", "80", Value::Null);

    model.stage_reset("b.port".into());
    assert_eq!(model.option_state("b.port".to_owned()), "");
    model.stage_reset("a.enable".into());
    assert_eq!(model.option_state("a.enable".to_owned()), "reset");

    assert_eq!(model.staged_input("a.enable".to_owned()), "true");

    let row = model.build_rows().into_iter().next().unwrap();
    assert_eq!(
        (
            row.key.as_str(),
            row.change_type.as_str(),
            row.before.as_str(),
            row.after.as_str()
        ),
        ("option:a.enable", "reset", "true", "")
    );
}

#[test]
fn restored_edits_never_replace_current_ones() {
    let mut model = model_with_managed();
    stage(&mut model, "b.port", "80", Value::Null);

    let mut saved = ChangeModel::default();
    stage(&mut saved, "b.port", "1", Value::Null);
    stage(&mut saved, "c.port", "2", Value::Null);
    saved.stage_package("vim".to_owned(), true);

    model.merge_staged(saved.changes.clone());

    assert_eq!(model.staged_input("b.port".to_owned()), "80");
    assert_eq!(model.staged_input("c.port".to_owned()), "2");
    assert_eq!(status(&model, "c.port"), "pending");
    assert_eq!(
        model
            .checks
            .get(&setting("b.port"))
            .map(|check| check.input.as_str()),
        Some("typed:80"),
        "the restored edit lost, so it must not replace the pending check"
    );
    assert_eq!(model.package_state("vim".to_owned()), "add");
}

#[test]
fn hub_messages_update_the_managed_state() {
    let mut model = model_with_managed();
    stage(&mut model, "b.port", "80", Value::Null);

    model.handle(ChangesMsg::Reset(Staged::Keep));
    assert!(!model.ready());
    assert_eq!(model.option_state("b.port".to_owned()), "set");

    model.handle(ChangesMsg::Managed(Err(ManagedError::File(
        HubError::invalid("unreadable"),
    ))));
    assert_eq!(
        (model.ready(), model.error()),
        (false, "unreadable".to_owned())
    );

    let mut saved = ManagedState::default();
    saved.packages.insert("htop".into());
    model.handle(ChangesMsg::Saved(saved));
    assert!(model.ready());
    assert_eq!(model.managed_count(), 1_i32);

    model.handle(ChangesMsg::Reset(Staged::Drop));
    assert_eq!(model.option_state("b.port".to_owned()), "");
    assert_eq!(model.checks_pending(), 0_i32);
}

#[test]
fn previews_explain_why_they_cannot_render() {
    let model = model_with_managed();
    let no_system = model.preview();
    assert_eq!(no_system, "# Cannot render:\n# No system is selected yet");
}

#[test]
fn a_specialisation_has_its_own_value_check_and_row() {
    let mut model = model_with_managed();
    let gaming = || json!({ "specialisation": "gaming" });
    assert_eq!(stage(&mut model, "b.port", "80", Value::Null), "");
    assert_eq!(stage(&mut model, "b.port", "81", gaming()), "");

    let read =
        |changes: &ChangeModel, name: &str| changes.setting("b.port".to_owned(), name.to_owned());

    let (normal, inner) = (read(&model, ""), read(&model, "gaming"));
    assert_eq!(
        (&normal["input"], &inner["input"]),
        (&json!("80"), &json!("81"))
    );
    assert_eq!(normal["elsewhere"], json!(["gaming"]));
    assert_eq!(inner["elsewhere"], json!([]));
    assert_eq!(model.specialisations(), json!(["gaming"]));

    let checked = SettingName {
        specialisation: Some("gaming".parse().unwrap()),
        ..setting("b.port")
    };

    model.on_checked(checked, "typed:81".to_owned(), Ok(TypeCheck::Valid), None);
    assert_eq!(read(&model, "gaming")["check"], "ok");
    assert_eq!(read(&model, "")["check"], "pending");

    let rows: Vec<(String, String)> = model
        .build_rows()
        .into_iter()
        .map(|row| (row.key, row.specialisation))
        .collect();

    assert_eq!(
        rows,
        [
            ("option:b.port", ""),
            ("specialisation:gaming:option:b.port", "gaming"),
        ]
        .map(|(key, name)| (key.to_owned(), name.to_owned()))
    );

    model.unstage("specialisation:gaming:option:b.port".to_owned());
    assert_eq!(model.specialisations(), json!([]));
    assert_eq!(model.staged_input("b.port".to_owned()), "80");
}

#[test]
fn a_staged_reset_shows_no_value() {
    let mut model = model_with_managed();
    let read = |changes: &ChangeModel| changes.setting("a.enable".to_owned(), String::new());
    assert_eq!(read(&model)["state"], "managed");

    model.stage_reset("a.enable".to_owned());
    let reset = read(&model);
    assert_eq!(reset["state"], "reset");
    assert_eq!(
        (&reset["input"], &reset["settings"]),
        (&json!(""), &json!({}))
    );
}

#[test]
fn a_refused_name_or_value_creates_no_specialisation() {
    let mut model = model_with_managed();

    let named = stage(
        &mut model,
        "b.port",
        "1",
        json!({ "specialisation": "a b" }),
    );

    assert_eq!(named, model.check_specialisation("a b".to_owned()));
    assert!(named.contains("Start with a letter"), "{named}");

    assert_ne!(
        stage(
            &mut model,
            "b.port",
            "x",
            json!({ "specialisation": "gaming" })
        ),
        ""
    );
    assert_eq!(model.specialisations(), json!([]));
    assert!(model.changes.is_empty());
}

#[test]
fn packages_go_into_a_specialisation() {
    let mut model = model_with_managed();
    let add = |changes: &mut ChangeModel, add: bool| {
        changes.stage_package_in("git".to_owned(), add, "gaming".to_owned())
    };

    assert_eq!(add(&mut model, true), "");
    assert_eq!(model.package_state("git".to_owned()), "managed");
    assert_eq!(
        model.package_states("git".to_owned()),
        json!([{ "name": "gaming", "state": "add" }])
    );

    model.managed = model.plan();
    model.normalize();
    assert_eq!(add(&mut model, false), "");
    model.stage_reset_in("none".to_owned(), "gaming".to_owned());
    assert!(model.plan().specialisations.is_empty());
}

#[test]
fn options_of_another_page_are_staged_together_and_a_new_secret_is_checked_without_the_system() {
    let mut model = model_with_managed();
    let read = ManagedOption {
        mode: InputMode::Expression,
        ..ManagedOption::typed("string", "config.sops.secrets.wifi.path")
    };

    model.handle(ChangesMsg::Options(vec![
        ("a.enable".into(), None),
        ("services.x.passwordFile".into(), Some(read.clone())),
    ]));

    let option = setting("services.x.passwordFile");
    assert!(!model.plan().options.contains_key("a.enable"));
    assert_eq!(model.stand_in(&option), None, "the system may have it");

    model.handle(ChangesMsg::Options(vec![(
        "sops.secrets.wifi.owner".into(),
        Some(ManagedOption::typed("string", "alice")),
    )]));

    assert_eq!(
        model.stand_in(&option).as_deref(),
        Some("\"/run/secrets/wifi\"")
    );
    assert_eq!(model.plan().options["services.x.passwordFile"], read);
}

#[test]
fn a_quoted_text_of_an_older_version_is_edited_without_its_quotes() {
    let mut model = model_with_managed();

    for (name, input) in [("quoted", "\"Alice\""), ("expression", "config.a")] {
        model.managed.options.insert(
            name.into(),
            ManagedOption::typed("string, not containing newlines or colons", input),
        );
    }

    assert_eq!(model.staged_input("quoted".to_owned()), "Alice");
    assert_eq!(model.staged_input("expression".to_owned()), "config.a");
}
