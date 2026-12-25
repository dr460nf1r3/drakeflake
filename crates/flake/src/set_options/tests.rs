use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;
use crate::flake_target::SystemKind;

fn target() -> Target {
    Target {
        flake: "/etc/nixos".to_owned(),
        host: "alpha".into(),
        kind: SystemKind::NixOs,
    }
}

#[test]
fn a_missing_default_is_not_a_default_of_null() {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(
        r#"{"a.b":{"user":null,"loc":["a","b"],"value":null,"definitions":[{"file":"x.nix","without":null},{"file":"y.nix"}]},
        "home-manager.users.alice.c":{"user":"alice","loc":["c"],"value":1,"definitions":[]}}"#,
    ))]);

    let options = set_options(&Nix::new(exec), &target(), &[vec!["a".to_owned()]]).unwrap();

    assert_eq!(options[0].definitions[0].without, Some(Value::Null));
    assert_eq!(options[0].definitions[1].without, None);
    assert_eq!(options[1].user, Some("alice".into()));
}

#[test]
fn an_option_that_fails_is_left_out_of_the_next_try() {
    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(failure(
            "error:\n … while evaluating attribute 'a.b'\n error: infinite recursion encountered",
        )),
        Ok(success("{}")),
    ]);

    let options = set_options(&Nix::new(exec), &target(), &[vec!["a".to_owned()]]).unwrap();

    assert_eq!(options, []);
    let calls = runner.calls();
    let apply = calls[1].arg_after("--apply").unwrap();
    assert!(apply.contains(r#"[\"a.b\"]"#), "{apply}");
}
