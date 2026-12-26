use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;
use crate::error::ClosureError;
use crate::read::read;

/// The system needs `path` and `etc`. Both need `lib`, and only `app` needs `data`.
const ANSWER: &str = r#"{
  "/nix/store/a-nixos-system-alpha": {"narSize": 1, "references": ["/nix/store/b-system-path", "/nix/store/c-etc"]},
  "/nix/store/b-system-path": {"narSize": 2, "references": ["/nix/store/d-app-1.0"]},
  "/nix/store/c-etc": {"narSize": 4, "references": ["/nix/store/f-lib-2.0", "/nix/store/c-etc"]},
  "/nix/store/d-app-1.0": {"narSize": 8, "references": ["/nix/store/e-data", "/nix/store/f-lib-2.0", "/nix/store/g-lib-3.0-man"]},
  "/nix/store/e-data": {"narSize": 16, "references": []},
  "/nix/store/f-lib-2.0": {"narSize": 32, "references": []},
  "/nix/store/g-lib-3.0-man": {"narSize": 64, "references": []}
}"#;

fn closure() -> Closure {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(ANSWER))]);

    read(&exec, &["/nix/store/a-nixos-system-alpha".into()], None).unwrap()
}

fn package<'a>(closure: &'a Closure, name: &str) -> &'a Package {
    closure
        .packages()
        .find(|package| package.path.ends_with(name))
        .unwrap()
}

#[test]
fn only_what_nothing_else_needs_counts_as_freed() {
    let closure = closure();

    assert_eq!(closure.total(), 127);
    assert_eq!(package(&closure, "d-app-1.0").freed, 8 + 16 + 64);
    assert_eq!(package(&closure, "c-etc").freed, 4);
    assert_eq!(package(&closure, "f-lib-2.0").freed, 32);
    assert_eq!(package(&closure, "a-nixos-system-alpha").freed, 127);
}

#[test]
fn only_the_first_root_is_the_system() {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(ANSWER))]);
    let roots = [
        "/nix/store/a-nixos-system-alpha".into(),
        "/nix/store/e-data".into(),
    ];

    let closure = read(&exec, &roots, None).unwrap();

    let systems: Vec<&str> = closure
        .packages()
        .filter(|package| package.system)
        .map(|package| package.path.as_str())
        .collect();

    assert_eq!(systems, ["/nix/store/a-nixos-system-alpha"]);
}

#[test]
fn each_direct_user_gives_a_chain_and_a_known_origin_comes_first() {
    let closure = closure();
    let reasons = closure.reasons("/nix/store/f-lib-2.0", 5).unwrap();

    assert_eq!(
        reasons.chains,
        [
            (
                Origin::SystemPackages,
                ["nixos-system-alpha", "system-path", "app-1.0", "lib-2.0"]
                    .map(str::to_owned)
                    .to_vec()
            ),
            (
                Origin::System,
                ["nixos-system-alpha", "etc", "lib-2.0"]
                    .map(str::to_owned)
                    .to_vec()
            ),
        ]
    );
    assert_eq!(closure.reasons("/nix/store/f-lib-2.0", 1).unwrap().more, 1);
    assert_eq!(closure.reasons("/nix/store/z-gone", 5), None);
}

#[test]
fn versions_of_one_name_are_marked() {
    let closure = closure();

    assert!(package(&closure, "f-lib-2.0").several);
    assert!(!package(&closure, "d-app-1.0").several);
}

#[test]
fn an_older_nix_is_asked_without_the_format() {
    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(failure("error: unrecognised flag '--json-format'")),
        Ok(success(ANSWER)),
    ]);

    read(&exec, &["/nix/store/a-nixos-system-alpha".into()], None).unwrap();

    assert!(!runner.calls()[1].has_arg("--json-format"));
}

#[test]
fn a_failure_shows_what_nix_said() {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(failure("warning: x\nerror: no daemon"))]);
    let error = read(&exec, &["/nix/store/a".into()], None).unwrap_err();

    assert!(matches!(error, ClosureError::Nix(message) if message == "error: no daemon"));
}
