use drakeflake_exec::testing::{ScriptedRunner, failure, success};
use serde_json::json;

use super::*;

fn verdict(expected: Expected, answer: Result<Value, &'static str>) -> Verdict {
    let (_runner, exec) = ScriptedRunner::start(move |_| {
        Ok(match &answer {
            Ok(value) => success(&value.to_string()),
            Err(error) => failure(error),
        })
    });

    let target = Target {
        flake: "/flake".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    };

    let check = Check {
        option: "a.b".into(),
        expected,
    };

    verify(&Nix::new(exec), &target, &[check])
}

#[test]
fn a_value_is_compared_the_way_its_type_merges() {
    let text = |text: &str| NixValue::Str(text.to_owned());
    let list = NixValue::List(vec![text("b")]);

    for (expected, value) in [
        (Expected::written(&NixValue::Int(1), false), json!(1.0_f64)),
        (Expected::written(&list, true), json!(["a", "b"])),
        (Expected::written(&text("b\n"), true), json!("a\nb\nc\n")),
        (
            Expected::written(&NixValue::Raw("pkgs.git".to_owned()), false),
            json!({ "_drakeflakeDrv": "git" }),
        ),
        (Expected::Value(json!(["a", "b"])), json!(["b", "a"])),
    ] {
        assert_eq!(verdict(expected, Ok(value)), Verdict::AsWanted);
    }

    assert_eq!(
        verdict(Expected::written(&list, true), Ok(json!(["a"]))),
        Verdict::Different {
            option: "a.b".into(),
            value: display_value(&json!(["a"])),
        }
    );
}

#[test]
fn a_value_that_fails_now_is_broken_unless_it_failed_before() {
    assert!(matches!(
        verdict(Expected::AnyValue, Err("error: infinite recursion")),
        Verdict::Broken { option: _, error } if error.contains("infinite recursion")
    ));
    assert!(matches!(
        verdict(Expected::AnyValue, Ok(json!({ "_drakeflakeError": true }))),
        Verdict::Broken {
            option: _,
            error: _
        }
    ));
    assert!(matches!(
        verdict(Expected::WasBroken, Err("error: no")),
        Verdict::Unknown(_)
    ));
    assert!(matches!(
        verdict(Expected::WasBroken, Ok(json!({ "_drakeflakeError": true }))),
        Verdict::Unknown(_)
    ));
}

#[test]
fn a_value_that_cannot_be_read_before_is_told_apart() {
    let (_runner, exec) =
        ScriptedRunner::start(|_| Ok(success(&json!({ "_drakeflakeError": true }).to_string())));

    let checks = unchanged(
        &Nix::new(exec),
        &Target {
            flake: "/flake".to_owned(),
            host: "alpha".into(),
            ..Target::default()
        },
        vec!["a.b".into()],
    );

    assert_eq!(checks[0].expected, Expected::WasBroken);
}

/// Every write gives the flake a new folder in the store.
#[test]
fn a_file_of_the_flake_is_the_same_after_a_write() {
    let source = |digit: &str, rest: &str| format!("/nix/store/{}-source{rest}", digit.repeat(32));
    let value = |digit: &str, name: &str| {
        json!({
            "file": source(digit, name),
            "list": [source(digit, name), format!("a {}:b", source(digit, ""))],
        })
    };

    for (before, after) in [
        (value("a", "/x"), value("b", "/x")),
        (json!(source("a", "/x")), json!(source("b", "/x"))),
    ] {
        assert_eq!(
            verdict(Expected::Value(before), Ok(after)),
            Verdict::AsWanted
        );
    }

    for other in [
        json!(source("b", "/y")),
        json!(source("b", "s/x")),
        json!(format!("/nix/store/{}-other/x", "b".repeat(32))),
    ] {
        assert!(
            matches!(
                verdict(Expected::Value(json!(source("a", "/x"))), Ok(other.clone())),
                Verdict::Different {
                    option: _,
                    value: _
                }
            ),
            "{other}"
        );
    }
}
