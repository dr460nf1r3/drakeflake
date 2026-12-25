use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::*;
use crate::local_host::choose_host;
use crate::values::eval_value;

#[test]
fn host_choice() {
    let hosts = vec![
        Host {
            name: "a".into(),
            kind: SystemKind::NixOs,
        },
        Host {
            name: "b".into(),
            kind: SystemKind::Darwin,
        },
    ];

    let host = |name: &str| Host {
        name: name.into(),
        kind: SystemKind::NixOs,
    };

    assert_eq!(
        choose_host(&hosts, Some("b"), None).unwrap(),
        Host {
            name: "b".into(),
            kind: SystemKind::Darwin,
        }
    );
    choose_host(&hosts, Some("c"), None).unwrap_err();
    assert_eq!(choose_host(&hosts, None, Some("a")).unwrap(), host("a"));
    choose_host(&hosts, None, Some("z")).unwrap_err();
    assert_eq!(choose_host(&hosts[..1], None, None).unwrap(), host("a"));
    choose_host(&[], None, None).unwrap_err();
}

#[test]
fn hosts_of_this_machines_kind_come_first() {
    let names = || HostNames {
        nixos: vec!["box".to_owned(), "both".to_owned()],
        darwin: vec!["mac".to_owned(), "both".to_owned()],
        homes: vec!["alice@alpha".to_owned()],
    };

    let listed = |native| {
        names()
            .into_hosts(native)
            .into_iter()
            .map(|host| format!("{}:{}", host.kind.as_str(), host.name))
            .collect::<Vec<_>>()
    };

    assert_eq!(
        listed(SystemKind::NixOs),
        [
            "nixos:box",
            "nixos:both",
            "darwin:mac",
            "darwin:both",
            "home:alice@alpha"
        ]
    );
    assert_eq!(
        listed(SystemKind::Darwin),
        [
            "darwin:mac",
            "darwin:both",
            "nixos:box",
            "nixos:both",
            "home:alice@alpha"
        ]
    );

    let hosts = names().into_hosts(SystemKind::Darwin);
    assert_eq!(
        choose_host(&hosts, Some("both"), None).unwrap().kind,
        SystemKind::Darwin
    );
    assert_eq!(
        HostNames::default().into_hosts(SystemKind::NixOs),
        Vec::<Host>::new()
    );
}

#[test]
fn an_empty_preference_falls_back_and_ambiguity_names_the_hosts() {
    let hosts = ["a", "b"].map(|name| Host {
        name: name.into(),
        kind: SystemKind::NixOs,
    });

    assert_eq!(choose_host(&hosts, Some(""), Some("b")).unwrap().name, "b");
    assert!(matches!(
        choose_host(&hosts, Some(""), None),
        Err(FlakeError::SeveralHosts(names)) if names == "a, b"
    ));
    let missing = choose_host(&hosts, Some("c"), Some("a")).unwrap_err();
    assert_eq!(
        missing.to_string(),
        "Host \"c\" is not declared in this flake (found: a, b)"
    );
}

#[test]
fn fingerprints_tell_hosts_and_kinds_of_one_flake_apart() {
    let target = |host: &str, kind| Target {
        flake: "/etc/nixos".to_owned(),
        host: host.into(),
        kind,
    };

    let print =
        |host, kind| fingerprint_from(&Nix::system(), &target(host, kind), "sha256-abc").unwrap();

    let box_nixos = print("box", SystemKind::NixOs);
    assert!(box_nixos.starts_with("sha256-abc "), "{box_nixos}");
    assert!(
        box_nixos.ends_with(&format!(" v{EVAL_VERSION}")),
        "{box_nixos}"
    );
    assert_ne!(box_nixos, print("other", SystemKind::NixOs));
    assert_ne!(box_nixos, print("box", SystemKind::Darwin));
}

#[test]
fn every_nix_gives_a_content_hash() {
    let hash = |metadata: &'static str| {
        let (_, exec) = ScriptedRunner::start(move |call: &Call| {
            Ok(success(if call.has_arg("prefetch") {
                r#"{"hash":"sha256-prefetched"}"#
            } else {
                metadata
            }))
        });

        let target = Target {
            flake: "github:a/b".to_owned(),
            host: "box".into(),
            kind: SystemKind::NixOs,
        };

        content_hash(&Nix::new(exec), &target).unwrap()
    };

    assert_eq!(
        hash(r#"{"locked":{"narHash":"sha256-abc"},"fingerprint":"5bdc"}"#),
        "sha256-abc"
    );
    assert_eq!(hash(r#"{"locked":{},"fingerprint":"5bdc"}"#), "5bdc");
    assert_eq!(
        hash(r#"{"locked":{},"fingerprint":null}"#),
        "sha256-prefetched"
    );
}

#[test]
fn a_missing_output_is_told_from_a_failing_evaluation() {
    let cpp = "error: flake 'path:/x' does not provide attribute \
        'packages.x86_64-linux.darwinConfigurations', \
        'legacyPackages.x86_64-linux.darwinConfigurations' or 'darwinConfigurations'";

    assert!(is_missing_output(cpp, "darwinConfigurations"));
    assert!(is_missing_output(
        "error: attribute 'darwinConfigurations' missing",
        "darwinConfigurations"
    ));
    assert!(!is_missing_output(cpp, "nixosConfigurations"));

    let broken = "error:\n  \u{2026} while calling the 'throw' builtin\n  error: boom";
    assert!(!is_missing_output(broken, "darwinConfigurations"));
    assert!(!is_missing_output(
        "error: path '/x' does not exist",
        "nixosConfigurations"
    ));
    assert!(!is_missing_output(
        "error: attribute 'darwinConfigurations' has a missing option 'x'",
        "darwinConfigurations"
    ));
}

#[test]
fn hosts_of_a_flake_without_darwin_configurations_are_listed_purely() {
    let dir = tempfile::tempdir().unwrap();
    let flake = "{ outputs = _: { nixosConfigurations = { b = { }; a = { }; }; }; }";
    std::fs::write(dir.path().join("flake.nix"), flake).unwrap();

    let path = dir.path().canonicalize().unwrap();
    let hosts = list_hosts(&Nix::system(), &format!("path:{}", path.display())).unwrap();
    let names: Vec<_> = hosts.hosts.iter().map(|host| host.name.as_str()).collect();

    assert_eq!(names, ["a", "b"]);
    assert!(
        hosts
            .hosts
            .iter()
            .all(|host| host.kind == SystemKind::NixOs)
    );
}

#[test]
fn a_failing_evaluation_is_not_taken_for_a_missing_output() {
    let dir = tempfile::tempdir().unwrap();
    let flake = "{ outputs = _: { nixosConfigurations = throw \"boom\"; }; }";
    std::fs::write(dir.path().join("flake.nix"), flake).unwrap();

    let path = dir.path().canonicalize().unwrap();
    let err = list_hosts(&Nix::system(), &format!("path:{}", path.display())).unwrap_err();

    assert!(err.to_string().contains("boom"), "{err}");
}

#[test]
fn missing_flake_is_an_error() {
    list_hosts(&Nix::system(), "/nonexistent-flake-path").unwrap_err();
    let target = Target {
        flake: "/nonexistent-flake-path".to_owned(),
        host: "host".into(),
        ..Default::default()
    };

    eval_value(&Nix::system(), &target, &"services.printing.enable".into()).unwrap_err();
}

fn scripted_listing(
    nixos: &'static str,
    darwin_stderr: &'static str,
) -> (std::sync::Arc<ScriptedRunner>, Nix) {
    let (runner, exec) = ScriptedRunner::start(move |call| {
        if call.has_arg("path:/flake#nixosConfigurations") {
            Ok(success(nixos))
        } else {
            Ok(failure(if call.has_arg("path:/flake#homeConfigurations") {
                "error: the homes are broken"
            } else {
                darwin_stderr
            }))
        }
    });

    (runner, Nix::new(exec))
}

#[test]
fn a_flake_with_only_nixos_configurations_lists_those_hosts() {
    let missing = "error: flake 'path:/flake' does not provide attribute 'darwinConfigurations'";
    let (runner, nix) = scripted_listing(r#"["b","a"]"#, missing);

    let HostList { hosts, complete } = list_hosts(&nix, "path:/flake").unwrap();

    assert!(!complete, "the homes are broken");
    assert_eq!(
        hosts
            .iter()
            .map(|host| host.name.as_str())
            .collect::<Vec<_>>(),
        ["b", "a"]
    );
    assert!(hosts.iter().all(|host| host.kind == SystemKind::NixOs));

    let calls = runner.calls();
    assert_eq!(calls.len(), 3);
    assert!(calls.iter().all(|call| call.program == "nix"));
    assert!(
        calls
            .iter()
            .all(|call| call.cwd.as_deref() == Some(Path::new("/flake")))
    );
    assert!(calls.iter().all(|call| call.timeout == SHORT_TIMEOUT));
}

#[test]
fn homes_with_a_name_that_is_no_name_are_left_out() {
    let (_, exec) = ScriptedRunner::start(|call| {
        Ok(success(if call.has_arg("/flake#homeConfigurations") {
            r#"["alice@alpha","bob@beta.example","-x","a b","${evil}"]"#
        } else {
            "[]"
        }))
    });

    let HostList { hosts, complete } = list_hosts(&Nix::new(exec), "/flake").unwrap();

    assert!(!complete);

    assert_eq!(
        hosts,
        ["alice@alpha", "bob@beta.example"].map(|name| Host {
            name: name.into(),
            kind: SystemKind::Home,
        })
    );
}

#[test]
fn an_evaluation_error_in_one_output_fails_the_listing() {
    let (_, nix) = scripted_listing(r#"["a"]"#, "error: boom");

    let error = list_hosts(&nix, "path:/flake").unwrap_err();

    assert!(error.to_string().contains("boom"), "{error}");
}

#[test]
fn the_worktree_state_follows_the_content_of_tracked_edits() {
    let state = |diff: &'static str, ok: bool| {
        let (runner, exec) = ScriptedRunner::start(move |_| {
            Ok(if ok {
                success(diff)
            } else {
                failure("not a git repository")
            })
        });

        let target = Target {
            flake: "/flake".to_owned(),
            host: "box".into(),
            kind: SystemKind::NixOs,
        };

        let state = worktree_state(&Nix::new(exec), &target);
        let calls = runner.calls();
        assert!(calls[0].has_arg("diff") && calls[0].has_arg("HEAD"));
        assert!(!calls[0].has_arg("status"), "untracked files would count");
        assert!(calls[0].has_arg("--no-textconv"), "a filter could decrypt");
        state
    };

    let first = state("-a\n+b\n", true);
    assert_eq!(first.len(), 16);
    assert_ne!(first, state("-a\n+c\n", true), "a second edit of one file");
    assert_eq!(first, state("-a\n+b\n", true));
    assert_eq!(state("", false), "");
}
