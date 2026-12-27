use drakeflake_state::Customisation;
use serde_json::json;

use super::model_with_managed;
use crate::hub::ChangesMsg;
use crate::hub::test_support::console_lines;

fn custom(value: &serde_json::Value) -> Customisation {
    serde_json::from_value(value.clone()).unwrap()
}

#[test]
fn a_customised_package_is_one_row_until_it_is_unstaged() {
    let mut model = model_with_managed();
    let changes = custom(&json!({"arguments": {"withX": {"switch": true}}, "skip_tests": true}));

    model.handle(ChangesMsg::Customised("git".into(), changes));
    model.refresh();

    let row = &model.rows[0];
    assert_eq!(
        (row.kind.as_str(), row.after.as_str(), row.note.as_str()),
        ("customised", "package", "withX = true, doCheck = false")
    );
    assert_eq!(model.customised("git".to_owned()), "package");
    assert_eq!(model.package_state("git".to_owned()), "managed");

    let key = row.key.clone();
    model.unstage(key);
    assert_eq!(model.customised("git".to_owned()), "");
    assert_eq!(model.rows.len(), 0);
}

#[test]
fn another_version_is_named_in_the_row() {
    let mut model = model_with_managed();
    let changes = custom(&json!({
        "source": {
            "version": "9.1.0",
            "from": {"github": {"repo": "aristocratos/btop", "at": {"tag": "v9.1.0"}}},
            "hash": "sha256-m3Rndw0rnTBLhs15KqokzIOWuYl6aoPqEu2MHWpXRCs=",
        },
        "dropped_patches": ["paths.patch"],
    }));

    model.handle(ChangesMsg::Customised("btop".into(), changes));
    model.refresh();

    assert_eq!(model.rows[0].note, "version 9.1.0, without paths.patch");
}

#[test]
fn a_saved_customisation_is_listed_and_can_be_removed() {
    let mut model = model_with_managed();
    model.managed.customised.insert(
        "mpv".into(),
        custom(&json!({"scope": "overlay", "skip_tests": true})),
    );

    assert_eq!(model.managed_list()[2]["kind"], "customised");

    model.stage_uncustomised("mpv".to_owned());
    assert_eq!(model.rows[0].change_type, "remove");
}

#[test]
fn a_customisation_that_cannot_be_staged_is_named_in_the_console() {
    let mut model = model_with_managed();
    let broken = custom(&json!({"arguments": {"src": {"expression": "a b ("}}}));

    model.handle(ChangesMsg::Customised("git".into(), broken));

    assert!(
        console_lines(&model.hub)
            .iter()
            .any(|line| line.contains("git is not staged"))
    );
}
