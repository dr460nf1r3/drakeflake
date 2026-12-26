use drakeflake_exec::testing::{Call, ScriptedRunner, failure as failed, success};
use drakeflake_exec::{Captured, ExecError};

use super::*;

const ONE: &str = r#"{"default":{"packages":[{"name":"hello","version":"2.12"}],"hook":true}}"#;

fn last(call: &Call) -> String {
    call.args.last().unwrap().to_string_lossy().into_owned()
}

fn read(
    answer: impl Fn(&Call) -> Result<Captured, ExecError> + Send + Sync + 'static,
) -> Result<DevShells, FlakeError> {
    let (runner, exec) = ScriptedRunner::start(answer);
    let found = read_shells(&Nix::new(exec), Path::new("/work/a b"));

    for call in runner.calls() {
        assert_eq!(call.cwd.as_deref(), Some(Path::new("/work/a b")));
        assert!(call.has_arg("--no-accept-flake-config") && call.has_arg("--no-write-lock-file"));
        assert!(
            !call
                .args
                .iter()
                .any(|arg| arg.to_string_lossy().contains("/work"))
        );
    }

    found
}

fn platforms(others: &str) -> Captured {
    success(&format!("[\"{}\"{others}]", platform()))
}

#[test]
fn shells_of_this_machine_are_listed_and_the_rest_is_counted() {
    let found = read(|call| {
        if last(call) == ".#devShells" {
            Ok(platforms(",\"riscv64-linux\",\"i686-linux\""))
        } else {
            Ok(success(ONE))
        }
    })
    .unwrap();

    assert_eq!(found.other_platforms, 2);
    let [shell] = found.shells.as_slice() else {
        panic!("{found:?}")
    };

    let facts = shell.facts.as_ref().unwrap();

    assert_eq!(shell.name, "default");
    assert_eq!(facts.packages[0].version, "2.12");
    assert!(facts.hook);
}

#[test]
fn a_flake_without_shells_is_no_error() {
    let none = read(|_| {
        Ok(failed(
            "error: flake 'path:/x' does not provide attribute 'devShells'",
        ))
    })
    .unwrap();

    assert!(none.shells.is_empty() && none.other_platforms == 0);

    let elsewhere = read(|_| Ok(success("[\"riscv64-linux\"]"))).unwrap();
    assert!(elsewhere.shells.is_empty() && elsewhere.other_platforms == 1);
}

#[test]
fn a_broken_shell_does_not_hide_the_others() {
    let found = read(|call| {
        let apply = call.args[call.args.len() - 3]
            .to_string_lossy()
            .into_owned();

        if last(call) == ".#devShells" {
            Ok(platforms(""))
        } else if apply == "builtins.attrNames" {
            Ok(success("[\"default\",\"broken\"]"))
        } else if apply.contains("all.\"default\"") {
            Ok(success(ONE))
        } else {
            Ok(failed("error: attribute 'nothing' missing"))
        }
    })
    .unwrap();

    let works: Vec<(&str, bool)> = found
        .shells
        .iter()
        .map(|shell| (shell.name.as_str(), shell.facts.is_ok()))
        .collect();

    assert_eq!(works, [("default", true), ("broken", false)]);
}

#[test]
fn a_flake_that_fails_is_an_error() {
    read(|_| Ok(failed("error: syntax error, unexpected end of file"))).unwrap_err();
}

#[test]
fn shell_names_reach_nix_as_one_attribute() {
    let reference = |name| shell_installable(name).unwrap();

    assert!(reference("default").ends_with(".\"default\""));
    assert!(reference("a.b").ends_with(".\"a.b\""));
    assert!(reference("a^b #%41;'").ends_with(".\"a%5Eb%20%23%2541%3B%27\""));

    for name in ["", "a\"b", "a\nb", "\u{1b}[2J"] {
        assert_eq!(shell_installable(name), None, "{name:?}");
    }
}
