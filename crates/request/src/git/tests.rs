use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};

use super::*;

const HTTPS: &str = "https://example.org/r.git";

fn env(call: &Call, name: &str) -> Option<String> {
    let (_, value) = call.env.iter().find(|(key, _)| key == name)?;
    value.to_str().map(str::to_owned)
}

#[test]
fn references_are_listed_without_any_prompt() {
    let (runner, exec) =
        ScriptedRunner::answering(vec![Ok(success("abc\trefs/heads/main\nno reference\n"))]);

    assert_eq!(
        references(&exec, HTTPS, ["main"]).unwrap(),
        [Reference {
            name: "refs/heads/main".to_owned(),
            commit: "abc".to_owned(),
        }]
    );

    let calls = runner.calls();
    let [call] = calls.as_slice() else {
        panic!("{calls:?}");
    };

    assert_eq!(call.program, "git");
    assert_eq!(call.args, ["ls-remote", "--", HTTPS, "main"]);
    assert_eq!(env(call, "GIT_TERMINAL_PROMPT").as_deref(), Some("0"));
    assert_eq!(env(call, "GIT_ASKPASS").as_deref(), Some(""));
    assert_eq!(env(call, "SSH_ASKPASS").as_deref(), Some(""));
    assert_eq!(env(call, "SSH_ASKPASS_REQUIRE").as_deref(), Some("never"));
    assert_eq!(env(call, "LC_ALL").as_deref(), Some("C"));
    assert_eq!(env(call, SSH_VAR), None);
}

#[test]
fn a_failure_names_the_cause_and_not_the_advice() {
    let advice = "fatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.\n";

    let cases = [
        (
            "remote: Not Found\nfatal: repository 'x' not found\n".to_owned(),
            "fatal: repository 'x' not found",
        ),
        (
            format!("git@example.org: Permission denied (publickey).\n{advice}"),
            "git@example.org: Permission denied (publickey).",
        ),
        (
            advice.to_owned(),
            "fatal: Could not read from remote repository.",
        ),
        ("  \n".to_owned(), "git ls-remote failed"),
    ];

    for (stderr, expected) in cases {
        let (_runner, exec) = ScriptedRunner::answering(vec![Ok(failure(&stderr))]);
        let error = references(&exec, HTTPS, ["main"]).unwrap_err();
        assert_eq!(error.to_string(), expected);
    }
}

#[test]
fn the_ssh_command_of_the_user_is_kept() {
    let answers = vec![
        Ok(success("ssh -i key\n")),
        Ok(success("\n")),
        Ok(failure("")),
    ];

    let (runner, exec) = ScriptedRunner::answering(answers);
    let dir = Some(Path::new("/flake"));

    let commands = [
        ssh_command(&exec, dir, Some("ssh -v".into())),
        ssh_command(&exec, dir, None),
        ssh_command(&exec, dir, None),
        ssh_command(&exec, None, None),
    ];

    assert_eq!(
        commands,
        [
            "ssh -v -oBatchMode=yes",
            "ssh -i key -oBatchMode=yes",
            "ssh -oBatchMode=yes",
            "ssh -oBatchMode=yes"
        ]
    );
    assert_eq!(runner.calls()[0].cwd.as_deref(), dir);
}

#[test]
fn an_address_for_ssh_never_asks_for_a_password() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success("")));
    references(&exec, "ssh://git@example.org/r.git", ["HEAD"]).unwrap();

    let calls = runner.calls();
    let command = env(calls.last().unwrap(), SSH_VAR).unwrap();
    assert!(command.ends_with(" -oBatchMode=yes"), "{command}");
}

#[test]
fn a_fetch_never_asks_and_runs_no_hook() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success("")));
    fetch(&exec, Path::new("/flake"), "origin").unwrap();

    let calls = runner.calls();
    let call = calls.last().unwrap();

    assert!(call.has_arg("core.hooksPath=/dev/null"));
    assert_eq!(call.arg_after("--"), Some("origin"));
    assert_eq!(call.cwd.as_deref(), Some(Path::new("/flake")));
    assert_eq!(env(call, "GIT_TERMINAL_PROMPT").as_deref(), Some("0"));
    assert!(env(call, SSH_VAR).unwrap().ends_with(" -oBatchMode=yes"));
}
