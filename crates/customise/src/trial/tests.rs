use std::sync::Arc;

use drakeflake_exec::testing::{ScriptedRunner, failure, success};
use drakeflake_exec::{ExecError, LONG_TIMEOUT};
use drakeflake_state::{SourceChange, SourceRef, Upstream};

use super::*;

fn target() -> Target {
    Target {
        flake: "github:owner/flake".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    }
}

fn custom(arguments: &[(&str, Argument)]) -> Customisation {
    Customisation {
        arguments: arguments
            .iter()
            .map(|(name, argument)| (name.parse().unwrap(), argument.clone()))
            .collect(),
        ..Customisation::default()
    }
}

fn newer() -> SourceChange {
    SourceChange {
        version: "8.99".parse().unwrap(),
        from: Upstream::Github {
            repo: "curl/curl".parse().unwrap(),
            at: SourceRef::Tag("curl-8_99".parse().unwrap()),
        },
        hash: format!("sha256-{}=", "a".repeat(43)).parse().unwrap(),
    }
}

/// Fails while the expression has the text.
fn failing_with(text: &'static str, message: &'static str) -> (Arc<ScriptedRunner>, Nix) {
    let (runner, exec) = ScriptedRunner::start(move |call| {
        let apply = call.arg_after("--apply").unwrap();

        Ok(if apply.contains(text) {
            failure(message)
        } else {
            success("\"/nix/store/x.drv\"")
        })
    });

    (runner, Nix::new(exec))
}

#[test]
fn the_argument_that_fails_alone_is_blamed() {
    let (runner, nix) = failing_with("withB = true", "error: assertion failed");
    let custom = custom(&[
        ("withA", Argument::Switch(true)),
        ("withB", Argument::Switch(true)),
        ("withC", Argument::Switch(true)),
    ]);

    let error = verify(&nix, &target(), &"curl".into(), &custom).unwrap_err();

    assert_eq!(error.argument().unwrap().as_str(), "withB");
    assert_eq!(runner.calls().len(), 3);
}

#[test]
fn an_argument_the_package_does_not_take_is_named_at_once() {
    let (runner, nix) = failing_with(
        "withB",
        "error: function 'anonymous lambda' called with unexpected argument 'withB'",
    );

    let custom = custom(&[
        ("withA", Argument::Switch(true)),
        ("withB", Argument::Switch(true)),
    ]);

    let error = verify(&nix, &target(), &"curl".into(), &custom).unwrap_err();

    assert_eq!(error.argument().unwrap().as_str(), "withB");
    assert_eq!(runner.calls().len(), 1);
}

#[test]
fn a_failure_of_the_build_section_blames_no_argument() {
    let (_runner, nix) = failing_with("doCheck", "error: no");
    let custom = Customisation {
        skip_tests: true,
        ..custom(&[("withA", Argument::Switch(true))])
    };

    let error = verify(&nix, &target(), &"curl".into(), &custom).unwrap_err();
    assert_eq!(error.argument(), None);
}

#[test]
fn an_overlay_the_system_cannot_use_is_refused() {
    let (_runner, nix) = failing_with("extendModules", "error: infinite recursion encountered");
    let alone = custom(&[("withA", Argument::Switch(true))]);
    let everywhere = Customisation {
        scope: CustomScope::Overlay,
        ..alone.clone()
    };

    assert_eq!(
        verify(&nix, &target(), &"zlib".into(), &alone).unwrap(),
        None
    );

    let error = verify(&nix, &target(), &"zlib".into(), &everywhere).unwrap_err();
    assert_eq!(error.argument(), None);
    assert!(error.to_string().contains("needs the package itself"));
}

#[test]
fn an_error_leaves_out_the_place_in_our_own_expression() {
    let (_runner, nix) = failing_with(
        "doCheck",
        "error: attribute 'gone' missing\n       at «string»:9:12:\n            8|   drakeflakeBase.override {\n            9|     a = pkgs.gone;",
    );

    let custom = Customisation {
        skip_tests: true,
        ..Customisation::default()
    };

    let error = verify(&nix, &target(), &"curl".into(), &custom).unwrap_err();
    assert_eq!(error.to_string(), "attribute 'gone' missing");
}

#[test]
fn a_check_that_takes_too_long_blames_no_argument() {
    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(failure("error: no")),
        Err(ExecError::TimedOut {
            program: "nix".to_owned(),
            after: LONG_TIMEOUT,
        }),
    ]);

    let custom = custom(&[("withA", Argument::Switch(true))]);
    let error = verify(&Nix::new(exec), &target(), &"curl".into(), &custom).unwrap_err();

    assert_eq!(error.argument(), None);
    assert_eq!(runner.calls().len(), 2);
}

#[test]
fn a_wrong_expression_is_refused_without_nix() {
    let (runner, nix) = failing_with("", "");
    let custom = custom(&[("src", Argument::Expression("a b (".to_owned()))]);
    let error = verify(&nix, &target(), &"curl".into(), &custom).unwrap_err();

    assert_eq!(error.argument().unwrap().as_str(), "src");
    assert_eq!(runner.calls().len(), 0);
}

#[test]
fn nixpkgs_is_asked_about_the_arguments_and_the_version() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(
        r#"{"curl": {"missing": [], "reached": "9.0"}, "gone": null}"#,
    ))]);

    let changed = Customisation {
        source: Some(newer()),
        ..custom(&[("withOld", Argument::Switch(true))])
    };

    let state = ManagedState {
        customised: [("curl".into(), changed), ("gone".into(), custom(&[]))].into(),
        ..ManagedState::default()
    };

    let found = standing(&Nix::new(exec), &target(), &state).unwrap();
    let curl = found[&PackageAttr::from("curl")].as_ref().unwrap();

    assert_eq!(curl.reached.as_deref(), Some("9.0"));
    assert_eq!(found[&PackageAttr::from("gone")], None);

    let calls = runner.calls();
    let apply = calls[0].arg_after("--apply").unwrap();
    assert!(
        apply.contains(r#""{\"curl\":{\"arguments\":[\"withOld\"],\"version\":\"8.99\"}"#),
        "{apply}"
    );
    assert!(
        apply.contains(r#"\"gone\":{\"arguments\":[],\"version\":null}"#),
        "{apply}"
    );
}

#[test]
fn a_changed_source_is_only_accepted_after_its_download() {
    let changed = Customisation {
        source: Some(newer()),
        ..Customisation::default()
    };

    for (answer, accepted) in [
        (success(""), true),
        (
            failure("error: hash mismatch in fixed-output derivation"),
            false,
        ),
    ] {
        let (runner, exec) =
            ScriptedRunner::answering(vec![Ok(success("\"/nix/store/x.drv\"")), Ok(answer)]);

        let checked = verify(&Nix::new(exec), &target(), &"curl".into(), &changed);
        assert_eq!(checked.is_ok(), accepted, "{checked:?}");

        if let Err(error) = checked {
            assert!(matches!(error, TrialError::Source(_)));
        }

        let calls = runner.calls();
        let built = calls[1].arg_after("--expr").unwrap();
        assert!(built.contains(r#"tag = "curl-8_99""#), "{built}");
    }
}

#[test]
fn a_test_build_holds_the_text_of_the_patch() {
    let patch = drakeflake_state::Patch {
        name: "fix.patch".parse().unwrap(),
        text: "+++ b/__FILE__\n".to_owned(),
    };

    let custom = Customisation {
        patches: vec![patch],
        ..Customisation::default()
    };

    let text = test_file(&target(), &"curl".into(), &custom).unwrap();
    assert!(text.contains("+++ b/__FILE__"));
}
