use drakeflake_plan::{HEADER, STATE_PREFIX};

use crate::ManagedState;

#[test]
fn a_field_of_a_newer_version_is_refused() {
    let newer = format!("{HEADER}{STATE_PREFIX}{{\"packages\":[\"vim\"],\"later\":[]}}\n");
    let error = ManagedState::parse(&newer).unwrap_err().to_string();
    assert!(
        error.contains("newer version") && error.contains("`later`"),
        "{error}"
    );
}

#[test]
fn a_field_of_a_newer_version_is_refused_at_every_depth() {
    let commit = "a".repeat(40);
    let hash = format!("sha256-{}=", "a".repeat(43));

    let cases = [
        r#"{"options":{"a.b":{"type":"string","input":"x","later":1}}}"#.to_owned(),
        r#"{"pinned":{"git":{"from":"channel:master","later":1}}}"#.to_owned(),
        format!(r#"{{"sources":{{"channel:master":{{"rev":"{commit}","hash":"{hash}","date":1,"later":1}}}}}}"#),
        r#"{"customised":{"git":{"scope":"package","later":1}}}"#.to_owned(),
        r#"{"customised":{"git":{"patches":[{"name":"a.patch","text":"","later":1}]}}}"#.to_owned(),
        format!(r#"{{"customised":{{"git":{{"source":{{"version":"1.0","from":{{"github":{{"repo":"git/git","at":{{"tag":"v1.0"}}}}}},"hash":"{hash}","later":1}}}}}}}}"#),
        format!(r#"{{"customised":{{"git":{{"source":{{"version":"1.0","from":{{"github":{{"repo":"git/git","at":{{"tag":"v1.0"}},"later":1}}}},"hash":"{hash}"}}}}}}}}"#),
        r#"{"flake_modules":[{"input":"disko","kind":"nixosModules","name":"disko","later":1}]}"#.to_owned(),
        r#"{"specialisations":{"gaming":{"options":{"a.b":{"type":"string","input":"x","later":1}}}}}"#.to_owned(),
    ];

    for state in cases {
        let error = ManagedState::parse(&format!("{HEADER}{STATE_PREFIX}{state}\n")).unwrap_err();
        assert!(error.to_string().contains("`later`"), "{state}: {error}");
    }
}

/// Everything that 1.0 and 1.1 could write.
#[test]
fn a_state_line_of_the_first_versions_is_read() {
    let commit = "a".repeat(40);
    let hash = format!("sha256-{}=", "a".repeat(43));
    let option =
        r#"{"type":"string","input":"x","priority":"force","mode":"expression","host":"alpha"}"#;

    let state = format!(
        r#"{{"options":{{"a.b":{option}}},"packages":["vim"],"pinned":{{"git":{{"from":"channel:master","note":"why"}}}},"modules":["lenovo/thinkpad"],"sources":{{"channel:master":{{"rev":"{commit}","hash":"{hash}","date":1}}}},"specialisations":{{"gaming":{{"options":{{}},"packages":["jq"]}}}}}}"#
    );

    ManagedState::parse(&format!("{HEADER}{STATE_PREFIX}{state}\n")).unwrap();
}

#[test]
fn state_lines_are_checked_when_present() {
    ManagedState::parse(HEADER).unwrap();
    let valid = format!(
        "{HEADER}{STATE_PREFIX}{{\"options\":{{\"a\":{{\"type\":\"boolean\",\"input\":\"true\",\"priority\":\"force\"}}}}}}\n"
    );

    ManagedState::parse(&valid).unwrap();

    let corrupt = format!("{HEADER}{STATE_PREFIX}{{\"options\":{{\"a\":{{\"input\":\"x\"}}}}}}\n");
    let err = ManagedState::parse(&corrupt).unwrap_err().to_string();
    assert!(
        err.starts_with("corrupt state line in drakeflake.nix"),
        "{err}"
    );
}
