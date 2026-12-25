use core::str::FromStr as _;

use serde_json::{Value, json};

use super::{option_name, package_attr};
use crate::{OptionIndex, PackageIndex, ParseError, ValueSnapshot, validate_object};

#[test]
fn option_entries_that_are_not_objects_are_skipped() {
    let index = OptionIndex::from_str(
        r#"{"a": ["text", "boolean"], "b": 3, "c": null, "d": "text", "e": {}}"#,
    )
    .unwrap();

    assert_eq!(index.len(), 1);
    assert!(index.get("e").is_some());
}

#[test]
fn option_fields_of_the_wrong_type_fall_back() {
    let index = OptionIndex::from_str(
        r#"{"a": {"type": 3, "readOnly": "yes", "declarations": "x.nix", "unknown": [1]}}"#,
    )
    .unwrap();

    let option = index.get("a").unwrap();
    assert_eq!(option.type_name, "unspecified");
    assert!(!option.read_only);
    assert_eq!(option.declarations, Vec::<String>::new());
    assert_eq!(option.description, "");
    assert_eq!(option.default_text, None);
    assert_eq!(option.example_text, None);
}

#[test]
fn an_entry_of_passwd_has_its_plain_type() {
    let index = OptionIndex::from_str(
        r#"{
            "a": {"type": "string, not containing newlines or colons"},
            "b": {"type": "null or (string, not containing newlines or colons)"}
        }"#,
    )
    .unwrap();

    assert_eq!(index.get("a").unwrap().type_name, "string");
    assert_eq!(index.get("b").unwrap().type_name, "null or (string)");
}

#[test]
fn doc_texts_keep_every_shape() {
    let index = OptionIndex::from_str(
        r#"{"a": {
            "description": {"_type": "mdDoc", "text": 3},
            "default": null,
            "example": {"name": "x"}
        }, "b": {
            "description": {"_type": "literalExpression", "text": "pkgs.hello"},
            "default": 1.5,
            "example": false
        }}"#,
    )
    .unwrap();

    let first = index.get("a").unwrap();
    assert_eq!(first.description, "");
    assert_eq!(first.default_text.as_deref(), Some("null"));
    assert_eq!(
        first.example_text.as_deref(),
        Some("{\n  \"name\": \"x\"\n}")
    );

    let second = index.get("b").unwrap();
    assert_eq!(second.description, "pkgs.hello");
    assert_eq!(second.default_text.as_deref(), Some("1.5"));
    assert_eq!(second.example_text.as_deref(), Some("false"));
}

#[test]
fn a_declaration_name_that_is_not_text_hides_the_url() {
    let index = OptionIndex::from_str(
        r#"{"a": {"declarations": [{"name": 3, "url": "https://u"}, {"url": 4}, {}, [], null, "b.nix"]}}"#,
    )
    .unwrap();

    let option = index.get("a").unwrap();
    assert_eq!(option.declarations, ["b.nix"]);
}

#[test]
fn package_fields_of_the_wrong_type_are_empty() {
    let index = PackageIndex::from_str(
        r#"{"a": {"v": 1, "d": ["x"]}, "b": ["1.0", "text"], "c": "x", "d": {}}"#,
    )
    .unwrap();

    assert_eq!(index.len(), 2);
    let package = index.entry_by_attr(&package_attr("a")).unwrap();
    assert_eq!(package.version, "");
    assert_eq!(package.description, "");
    assert!(index.contains(&package_attr("d")));
}

#[test]
fn snapshot_entries_of_the_wrong_shape_are_counted_but_skipped() {
    let snapshot = ValueSnapshot::from_str(
        r#"{"a": [true, ["/x.nix"]], "b": 3, "c": {"v": {"k": [1]}, "u": "/y.nix"}, "d": {"u": ["/z.nix", 4, null]}}"#,
    )
    .unwrap();

    assert_eq!(snapshot.option_count(), 4);
    assert_eq!(snapshot.len(), 1);
    assert_eq!(snapshot.value(&option_name("a")), None);
    assert_eq!(
        snapshot.value(&option_name("c")),
        Some(&json!({"k": [1_i32]}))
    );
    assert!(!snapshot.is_user_set(&option_name("c")));
    assert_eq!(snapshot.user_files(&option_name("d")), ["/z.nix"]);
    assert_eq!(snapshot.value(&option_name("d")), None::<&Value>);
}

#[test]
fn a_document_that_is_not_an_object_is_named_so() {
    for text in ["[1]", "null", "3", "\"x\""] {
        assert!(matches!(
            OptionIndex::from_str(text),
            Err(ParseError::NotAnObject("options.json"))
        ));
        assert!(matches!(
            PackageIndex::from_str(text),
            Err(ParseError::NotAnObject("package index"))
        ));
        assert!(matches!(
            ValueSnapshot::from_str(text),
            Err(ParseError::NotAnObject("value snapshot"))
        ));
    }
}

#[test]
fn text_after_the_object_is_a_json_error() {
    assert!(matches!(
        OptionIndex::from_str("{} {}"),
        Err(ParseError::Json {
            what: "options.json",
            source: _
        })
    ));
}

#[test]
fn the_light_check_refuses_what_the_full_parse_refuses() {
    let texts = [
        "",
        "{",
        "[1]",
        "null",
        "{} {}",
        "{}",
        r#"{"a": [1], "b": {"type": 3}}"#,
    ];

    for text in texts {
        assert_eq!(
            validate_object(text, "options.json").is_ok(),
            OptionIndex::from_str(text).is_ok(),
            "{text}"
        );
        assert_eq!(
            validate_object(text, "package index").is_ok(),
            PackageIndex::from_str(text).is_ok(),
            "{text}"
        );
        assert_eq!(
            validate_object(text, "value snapshot").is_ok(),
            ValueSnapshot::from_str(text).is_ok(),
            "{text}"
        );
    }

    assert!(matches!(
        validate_object("[1]", "package index"),
        Err(ParseError::NotAnObject("package index"))
    ));
}
