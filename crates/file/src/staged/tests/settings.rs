use drakeflake_plan::{InputMode, ManagedOption, Priority};
use serde::Deserialize as _;
use serde_json::Value;

use super::super::settings::SettingsInput;
use super::super::{check_key, parse_mode, priority_choices};

fn parse(json: &str) -> SettingsInput {
    let value: Value = serde_json::from_str(json).unwrap();
    SettingsInput::deserialize(&value).unwrap()
}

#[test]
fn settings_are_validated_and_normalized() {
    let typed = ManagedOption::typed("boolean", "true");

    let option = parse(r#"{"priority":"force","host":" box "}"#)
        .apply("services.x.enable", typed.clone())
        .unwrap();

    assert_eq!(option.priority, Some(Priority::Force));
    assert_eq!(
        option
            .host
            .as_ref()
            .map(drakeflake_render::HostName::as_str),
        Some("box")
    );

    let implicit = parse(r#"{"priority":"override"}"#)
        .apply("services.x.enable", typed.clone())
        .unwrap();

    assert_eq!(
        implicit.priority, None,
        "the implicit priority is stored as none chosen"
    );

    let error = |json: &str| {
        parse(json)
            .apply("a", typed.clone())
            .unwrap_err()
            .to_string()
    };

    let refused = |json: &str| {
        let value: Value = serde_json::from_str(json).unwrap();
        SettingsInput::from_value(&value).unwrap_err().to_string()
    };

    assert_eq!(
        refused(r#"{"priority":"loud"}"#),
        "Invalid settings: unknown priority \"loud\""
    );
    assert_eq!(
        refused(r#"{"mode":"weird"}"#),
        "Invalid settings: unknown input mode \"weird\""
    );
    assert_eq!(
        parse(r#"{"mode":"","priority":""}"#)
            .apply("a", typed.clone())
            .unwrap(),
        typed
    );
    assert!(error(r#"{"priority":"before"}"#).contains("does not apply"));
    assert!(
        parse(r#"{"host":"box"}"#)
            .apply("networking.hostName", ManagedOption::typed("string", "box"))
            .is_err(),
        "the host name cannot depend on itself"
    );

    let expression = parse(r#"{"mode":"expression"}"#)
        .apply("a", ManagedOption::typed("string", "config.x"))
        .unwrap();

    assert_eq!(expression.mode, InputMode::Expression);
    assert_ne!(check_key(&expression), check_key(&typed));
}

#[test]
fn modes_go_through_one_parser() {
    assert_eq!(parse_mode("").unwrap(), InputMode::Typed);
    assert_eq!(parse_mode("expression").unwrap(), InputMode::Expression);
    assert_eq!(
        parse_mode("weird").unwrap_err().to_string(),
        "Unknown input mode \"weird\""
    );

    let typed = priority_choices("list of string", "", InputMode::Typed);
    assert_eq!(typed.implicit, Priority::Merge);
    assert!(typed.choices.contains(&Priority::Before));
}

#[test]
fn invalid_settings_keep_the_json_error_as_their_source() {
    use std::error::Error as _;

    let error = SettingsInput::from_value(&serde_json::json!({ "mode": 3_u8 })).unwrap_err();

    assert!(error.source().is_some(), "{error}");
}
