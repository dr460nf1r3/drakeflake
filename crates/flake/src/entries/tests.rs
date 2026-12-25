use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

const USERS: &str = r#"{
    "names": ["root", "test"],
    "definitions": [{
        "name": "test",
        "file": "/nix/store/abc-source/configuration.nix",
        "paths": [["home"], ["openssh", "authorizedKeys", "keys"]]
    }],
    "required": []
}"#;

fn target() -> Target {
    Target {
        flake: "github:owner/flake".to_owned(),
        host: "alpha".into(),
        ..Target::default()
    }
}

#[test]
fn a_type_that_breaks_the_evaluation_is_read_without_its_needed_options() {
    let (runner, exec) = ScriptedRunner::start(|call| {
        Ok(
            if call
                .args
                .iter()
                .any(|arg| arg.to_string_lossy().contains("if true then"))
            {
                failure("error: attribute 'dagName' missing")
            } else {
                success(USERS)
            },
        )
    });

    let found = entries(&Nix::new(exec), &target(), &"users.users".into()).unwrap();

    assert_eq!(found.names, ["root", "test"]);
    assert_eq!(found.definitions[0].paths[1].len(), 3);
    assert_eq!(runner.calls().len(), 2);
}

#[test]
fn an_option_of_a_home_manager_user_is_looked_up_below_that_user() {
    let place = |name| place(SystemKind::NixOs, split_option_name(name));

    assert_eq!(
        place("home-manager.users.\"a.b\".programs.ssh.settings"),
        (
            OptionSource::HomeManager("a.b".into()),
            vec!["programs".to_owned(), "ssh".into(), "settings".into()]
        )
    );
    assert_eq!(place("home-manager.users").0, OptionSource::System);
}

#[test]
fn a_home_of_its_own_knows_the_files_of_home_manager() {
    let (tree, loc) = place(SystemKind::Home, split_option_name("programs.ssh.settings"));

    assert_eq!((tree, loc.len()), (OptionSource::Home, 3));
}
