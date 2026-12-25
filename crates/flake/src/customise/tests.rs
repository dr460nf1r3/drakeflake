use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::*;

const FACTS: &str = r#"{
  "arguments": {
    "openssl": {"at": ["/x.nix", 3, 5], "given": {"kind": "package", "name": "openssl", "version": "3.6"}},
    "odd": {"given": {"kind": "path"}},
    "withX": {"at": ["/x.nix", 4, 5], "given": {}}
  },
  "attributes": true, "configures": null,
  "source": {"given": false, "readOnly": true, "special": false},
  "sources": {"/x.nix": null}, "tests": false, "tools": ["cmake", null],
  "top": true, "unwrapped": null, "version": "1.0"
}"#;

fn target() -> Target {
    Target {
        flake: "github:owner/flake".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    }
}

fn apply(call: &Call) -> &str {
    call.arg_after("--apply").unwrap()
}

#[test]
fn the_facts_are_read_even_where_nix_gave_no_answer() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(FACTS))]);
    let facts = package_facts(&Nix::new(exec), &target(), &"curl".into())
        .unwrap()
        .unwrap();

    assert_eq!(
        facts.arguments["openssl"].given.kind,
        Some(GivenKind::Package)
    );
    assert_eq!(facts.arguments["odd"].given.kind, Some(GivenKind::Unknown));
    assert_eq!(facts.arguments["withX"].given, Given::default());
    assert!(facts.source.read_only);
    assert!(apply(&runner.calls()[0]).ends_with(r#""{\"attr\":\"curl\",\"probe\":true}")"#));
}

#[test]
fn a_value_that_cannot_be_compared_does_not_hide_the_package() {
    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(failure("error: infinite recursion encountered")),
        Ok(success(FACTS)),
    ]);

    assert!(
        package_facts(&Nix::new(exec), &target(), &"curl".into())
            .unwrap()
            .is_some()
    );
    assert!(apply(&runner.calls()[1]).ends_with(r#"\"probe\":false}")"#));
}

#[test]
fn an_attribute_that_is_no_package_has_no_facts() {
    let (_runner, exec) = ScriptedRunner::answering(vec![Ok(success("null"))]);

    assert_eq!(
        package_facts(&Nix::new(exec), &target(), &"lib".into()).unwrap(),
        None
    );
}

#[test]
fn arguments_and_packages_that_are_gone_are_told_apart() {
    let answer = r#"{"curl": ["http3Support"], "gone": null, "git": []}"#;
    let (_runner, exec) = ScriptedRunner::answering(vec![Ok(success(answer))]);
    let (curl, gone) = (PackageAttr::from("curl"), PackageAttr::from("gone"));

    let missing = missing_arguments(
        &Nix::new(exec),
        &target(),
        &[(&curl, vec!["http3Support"]), (&gone, vec![])].into(),
    )
    .unwrap();

    assert_eq!(missing["curl"], Some(vec!["http3Support".to_owned()]));
    assert_eq!(missing["gone"], None);
}

#[test]
fn a_test_build_starts_from_the_package_before_the_overlay() {
    let text = customised_file(&target(), &"curl".into(), "drakeflakeBase.override { }").unwrap();

    assert!(text.starts_with(
        r#"let sys = (builtins.getFlake "github:owner/flake").nixosConfigurations."alpha"; in"#
    ));
    assert!(text.contains(r#"drakeflakeBase = nixpkgsPackage prev "curl";"#));
    assert!(text.contains("\nin\ndrakeflakeBase.override { }"));
}
