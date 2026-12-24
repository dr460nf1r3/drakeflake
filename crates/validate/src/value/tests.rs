use serde_json::json;

use super::*;
use crate::option_type::OptionType;

const PORT: &str = "16 bit unsigned integer; between 0 and 65535 (both inclusive)";

#[test]
fn editor_text_follows_the_editor_of_the_type() {
    let cases = [
        ("floating point number", json!(0.5_f64), Some("0.5")),
        ("signed integer", json!(1.5_f64), None),
        ("absolute path", json!("/etc/hosts"), Some("/etc/hosts")),
        (r#"one of "a", 3"#, json!(3_i32), Some("3")),
        (r#"one of "a", 3"#, json!("a"), Some("a")),
        ("list of absolute path", json!(["/a", "/b"]), Some("/a\n/b")),
        ("list of boolean", json!([true, "no"]), None),
        ("list of string", json!(["", "a"]), None),
        ("list of string", json!(["a\nb"]), None),
        ("list of string", json!([]), Some("")),
        (
            r#"list of (one of "a", "b c")"#,
            json!(["a", "b c"]),
            Some("a\nb c"),
        ),
        ("package", json!({"_drakeflakeDrv": "hello-2.12"}), None),
        ("boolean", json!("true"), None),
    ];

    for (type_name, value, expected) in cases {
        assert_eq!(
            value_to_input(&OptionType::from(type_name), &value).as_deref(),
            expected,
            "{type_name}: {value}"
        );
    }
}

#[test]
fn placeholders_anywhere_make_a_value_unrepresentable() {
    assert_eq!(
        json_to_nix(&json!([1_i32, {"_drakeflakeOpaque": "lambda"}])),
        None
    );
    assert_eq!(
        json_to_nix(&json!({"a": {"b": {"_drakeflakeError": "x"}}})),
        None
    );
    assert_eq!(
        json_to_nix(&json!({"n": 1.25_f64, "list": [null]})),
        Some(NixValue::Attrs(vec![
            ("list".to_owned(), NixValue::List(vec![NixValue::Null])),
            ("n".to_owned(), NixValue::Float(1.25)),
        ]))
    );
}

#[test]
fn display_shows_placeholders_and_nests_sets() {
    assert_eq!(
        display_value(&json!({"_drakeflakeError": "boom"})),
        "«evaluation error»"
    );
    assert_eq!(display_value(&json!({})), "{ }");
    assert_eq!(
        display_value(&json!({"users": {"root": {"_drakeflakeOpaque": "function"}}, "x.y": []})),
        "{\n  users = {\n    root = «function»;\n  };\n  \"x.y\" = [ ];\n}"
    );
}

#[test]
fn parse_input_reads_back_every_value_to_input() {
    let cases = [
        ("boolean", json!(true)),
        ("boolean", json!(false)),
        ("signed integer", json!(-7_i64)),
        ("signed integer", json!(i64::MAX)),
        (PORT, json!(0_i64)),
        (PORT, json!(u16::MAX)),
        ("floating point number", json!(0.25_f64)),
        ("floating point number", json!(-3.0_f64)),
        ("string", json!("")),
        ("string", json!("a \"quoted\" ${x}\nsecond line")),
        ("strings concatenated with \"\\n\"", json!("one\ntwo")),
        ("absolute path", json!("/etc/hosts")),
        (r#"one of "a", "b c""#, json!("b c")),
        ("list of string", json!(["a", "b c", "${d}"])),
        ("list of signed integer", json!([1_i64, -2_i64, 3_i64])),
        ("list of boolean", json!([true, false])),
        (
            r#"list of (one of "a", "b c", 3)"#,
            json!(["b c", 3_i32, "a"]),
        ),
        ("null or string", json!(null)),
        ("null or string", json!("text")),
    ];

    for (type_name, value) in cases {
        let ty = OptionType::from(type_name);
        let message = format!("{type_name}: {value}");
        let input = value_to_input(&ty, &value).unwrap_or_else(|| panic!("{message}"));

        assert_eq!(
            crate::input::parse_input(&ty, &input).ok(),
            json_to_nix(&value),
            "{message}"
        );
    }
}
