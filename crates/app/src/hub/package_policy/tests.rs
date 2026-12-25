use std::fs;
use std::sync::Arc;

use drakeflake_exec::testing::{ScriptedRunner, success};
use drakeflake_flake::Target;
use drakeflake_plan::HEADER;
use serde_json::{Value, json};

use super::*;
use crate::hub::Hub;
use crate::hub::test_support::set_target;

fn answer(defined: &Value) -> Value {
    json!({
        "source": {"given": false, "readOnly": false, "special": false},
        "pkgsFiles": [],
        "listMerges": true,
        "overridden": false,
        "definedIn": defined,
        "packages": {
            "hello": {"name": "hello-2.12", "pname": "hello", "unfree": false, "insecure": false,
                "broken": false, "vulnerabilities": []},
            "steam": {"name": "steam-1.0", "pname": "steam", "unfree": true, "insecure": false,
                "also": ["steam-unwrapped"],
                "broken": false, "vulnerabilities": []},
            "olm": {"name": "olm-3.2.16", "pname": "olm", "unfree": false, "insecure": true,
                "broken": true, "vulnerabilities": ["CVE-2024-45191"]},
            "nope": null,
        },
    })
}

fn found(answer: Value) -> Vec<Problem> {
    problems(serde_json::from_value(answer).unwrap(), None)
}

fn by_hand(problems: &[Problem], kind: Kind) -> Option<&ByHand> {
    problems
        .iter()
        .find(|problem| problem.kind == kind)
        .unwrap()
        .by_hand
        .as_ref()
}

#[test]
fn a_package_that_builds_is_no_problem() {
    let found = found(answer(&json!({})));

    let kinds: Vec<(&str, Kind, &str)> = found
        .iter()
        .map(|problem| (problem.attr.as_str(), problem.kind, problem.name.as_str()))
        .collect();

    assert_eq!(
        kinds,
        [
            ("olm", Kind::Insecure, "olm-3.2.16"),
            ("olm", Kind::Broken, "olm-3.2.16"),
            ("steam", Kind::Unfree, "steam"),
        ]
    );
    assert_eq!(found[0].vulnerabilities, ["CVE-2024-45191"]);
    assert!(found.iter().all(|problem| problem.by_hand.is_none()));
}

#[test]
fn a_setting_of_another_file_is_named_and_not_touched() {
    let found = found(answer(&json!({
        "allowUnfreePredicate": ["/etc/nixos/a.nix"],
        "permittedInsecurePackages": ["/etc/nixos/b.nix"],
    })));

    let unfree = by_hand(&found, Kind::Unfree).unwrap();
    assert_eq!(unfree.cause, Cause::Defined);
    assert_eq!(unfree.files, ["/etc/nixos/a.nix"]);
    assert_eq!(
        unfree.line,
        r#"builtins.elem (lib.getName pkg) [ "steam" "steam-unwrapped" ]"#
    );

    let insecure = by_hand(&found, Kind::Insecure).unwrap();
    assert_eq!(insecure.files, ["/etc/nixos/b.nix"]);
    assert_eq!(insecure.line, r#""olm-3.2.16""#);
}

#[test]
fn a_predicate_for_insecure_packages_hides_the_list() {
    let found = found(answer(&json!({
        "allowInsecurePredicate": ["/etc/nixos/a.nix"],
        "permittedInsecurePackages": ["/etc/nixos/b.nix"],
    })));

    let insecure = by_hand(&found, Kind::Insecure).unwrap();
    assert_eq!(insecure.files, ["/etc/nixos/a.nix"]);
    assert!(insecure.line.contains("builtins.elem"), "{}", insecure.line);
}

#[test]
fn the_generated_file_is_no_other_file() {
    let dir = tempfile::tempdir().unwrap();
    let own = dir.path().join("drakeflake.nix");
    let user = dir.path().join("configuration.nix");
    fs::write(&own, format!("{HEADER}{{ }}")).unwrap();
    fs::write(&user, "{ nixpkgs.config.allowUnfree = false; }").unwrap();

    let found = found(answer(&json!({
        "permittedInsecurePackages": [own],
        "allowUnfree": [user],
    })));

    assert_eq!(by_hand(&found, Kind::Insecure), None);
    assert!(found.iter().all(|problem| !problem.every));
}

#[test]
fn a_package_set_of_the_flake_takes_no_settings() {
    for source in ["given", "readOnly", "special"] {
        let mut answer = answer(&json!({"allowUnfreePredicate": ["/etc/nixos/a.nix"]}));
        answer["source"][source] = true.into();
        answer["pkgsFiles"] = json!(["/etc/nixos/pkgs.nix"]);
        answer["listMerges"] = false.into();

        let found = found(answer);
        let unfree = by_hand(&found, Kind::Unfree).unwrap();
        assert_eq!(unfree.cause, Cause::Pkgs, "{source}");
        assert_eq!(unfree.files, ["/etc/nixos/pkgs.nix"]);
        assert_eq!(
            unfree.line,
            r#"config.allowUnfreePredicate = pkg: builtins.elem (lib.getName pkg) [ "steam" "steam-unwrapped" ];"#
        );
        assert_eq!(by_hand(&found, Kind::Insecure).unwrap().cause, Cause::Pkgs);
    }
}

#[test]
fn a_definition_with_a_priority_hides_the_generated_one() {
    let mut answer = answer(&json!({}));
    answer["overridden"] = true.into();

    let found = found(answer);
    let unfree = by_hand(&found, Kind::Unfree).unwrap();
    assert_eq!(unfree.cause, Cause::Priority);
    assert_eq!(
        unfree.line,
        r#"allowUnfreePackages = [ "steam" "steam-unwrapped" ];"#
    );
}

#[test]
fn an_exception_solves_its_problem() {
    let found = found(answer(&json!({})));
    let open = |plan: &ManagedState| {
        found
            .iter()
            .filter(|problem| !problem.is_solved(plan))
            .map(|problem| problem.kind)
            .collect::<Vec<_>>()
    };

    let mut plan = ManagedState::default();
    plan.permitted_insecure.insert("olm-3.2.15".to_owned());
    assert_eq!(open(&plan).len(), 3, "another version is not permitted");

    plan.permitted_insecure.insert("olm-3.2.16".to_owned());
    plan.allowed_unfree.insert("steam".to_owned());
    assert_eq!(open(&plan), [Kind::Broken, Kind::Unfree]);

    plan.allowed_unfree.insert("steam-unwrapped".to_owned());
    assert_eq!(open(&plan), [Kind::Broken]);

    plan.allowed_unfree = [drakeflake_state::EVERY_UNFREE.to_owned()].into();
    assert_eq!(open(&plan), [Kind::Broken]);
}

#[test]
fn a_request_answers_for_all_its_packages() {
    let text = answer(&json!({})).to_string();
    let (_runner, exec) = ScriptedRunner::start(move |_| Ok(success(&text)));
    let hub = Arc::new(Hub::with_context(exec));

    hub.check_packages(vec!["steam".into()]);
    assert!(hub.mail.packages.take().is_empty(), "no system is loaded");

    set_target(
        &hub,
        Some(Target {
            flake: "github:owner/flake".to_owned(),
            host: "alpha".into(),
            ..Target::default()
        }),
    );
    hub.check_packages(vec!["steam".into(), "olm".into()]);

    let posted = (0_u32..200_u32)
        .find_map(|_| {
            std::thread::sleep(core::time::Duration::from_millis(25));
            hub.mail.packages.take().pop()
        })
        .unwrap();

    let PackagesMsg::Problems(checked, found) = posted else {
        panic!("another answer came first");
    };

    assert_eq!(checked, ["olm", "steam"]);
    assert_eq!(found.len(), 3);
}
