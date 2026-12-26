use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

fn host(name: &str, kind: SystemKind) -> Host {
    Host {
        name: name.into(),
        kind,
    }
}

fn home(name: &str) -> Host {
    host(name, SystemKind::Home)
}

fn here(host: &str, nix_system: bool) -> Here {
    Here {
        host: Some(host.to_owned()),
        homes: home_names("alice", Some("alpha.example.org"), Some(host)),
        nix_system,
    }
}

#[test]
fn the_names_follow_the_order_of_home_manager() {
    assert_eq!(
        home_names("alice", Some("alpha.example.org"), Some("alpha.example")),
        [
            "alice@alpha.example.org",
            "alice@alpha.example",
            "alice@alpha",
            "alice"
        ]
    );
    assert_eq!(
        home_names("alice", Some("alpha"), Some("alpha")),
        ["alice@alpha", "alice"]
    );
    assert_eq!(home_names("alice", None, None), ["alice"]);
}

#[test]
fn the_first_name_that_exists_wins() {
    let homes = [home("alice"), home("bob@alpha"), home("alice@alpha")];
    let chosen = |hosts: &[Host]| choose(hosts, None, &here("alpha", false)).unwrap().name;

    assert_eq!(chosen(&homes), "alice@alpha");
    assert_eq!(chosen(&homes[..2]), "alice");
    assert_eq!(chosen(&homes[1..2]), "bob@alpha", "the only one");
    assert!(matches!(
        choose(
            &[home("bob@beta"), home("bob@gamma")],
            None,
            &here("alpha", false)
        ),
        Err(FlakeError::SeveralHosts(_))
    ));
}

#[test]
fn a_system_made_by_nix_goes_before_the_homes() {
    let both = [host("beta", SystemKind::NixOs), home("alice@alpha")];
    let chosen = |here: &Here| choose(&both, None, here).unwrap().name;

    assert_eq!(
        chosen(&here("alpha", true)),
        "beta",
        "as before homes were listed"
    );
    assert_eq!(chosen(&here("alpha", false)), "alice@alpha");
    assert_eq!(
        chosen(&here("beta", false)),
        "beta",
        "the name of this machine"
    );
}

#[test]
fn a_chosen_name_wins_over_every_guess() {
    let both = [
        host("beta", SystemKind::NixOs),
        home("alice@alpha"),
        home("bob"),
    ];

    let chosen = |name| choose(&both, Some(name), &here("beta", true)).unwrap();
    assert_eq!(chosen("bob"), home("bob"));
    assert_eq!(chosen(""), host("beta", SystemKind::NixOs));
    choose(&both, Some("carol"), &here("beta", true)).unwrap_err();
}

#[test]
fn the_full_name_is_only_asked_for_when_there_are_homes() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success("alpha.example.org\n")));

    // On macOS the short name comes from a program too.
    let full_name = || {
        let mut calls = runner.calls();
        calls.retain(|call| call.program == "hostname");
        calls
    };

    find_host(&exec, &[host("beta", SystemKind::NixOs)], None, None).unwrap();
    find_host(&exec, &[home("bob")], Some("bob"), None).unwrap();
    assert!(full_name().is_empty());

    find_host(&exec, &[home("bob")], None, None).unwrap();
    assert!(full_name()[0].has_arg("-f"));
    assert!(full_name()[0].timeout <= Duration::from_secs(1));
}

#[test]
fn a_saved_kind_is_told_apart_from_another_of_the_same_name() {
    let (_runner, exec) = ScriptedRunner::start(|_| Ok(success("")));
    let hosts = [host("alice", SystemKind::NixOs), home("alice")];
    let find = |kind| find_host(&exec, &hosts, Some("alice"), kind);

    assert_eq!(find(None).unwrap().kind, SystemKind::NixOs);
    assert_eq!(find(Some(SystemKind::Home)).unwrap().kind, SystemKind::Home);

    let error = find(Some(SystemKind::Darwin)).unwrap_err().to_string();
    assert!(error.contains("darwinConfigurations.alice"), "{error}");
    assert!(
        error.contains("found: nixosConfigurations.alice, homeConfigurations.alice"),
        "{error}"
    );
}
