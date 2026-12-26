use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

const FROM: &str = "/nix/store/a-app";
const TO: &str = "/nix/store/b-lib";

fn ask(answer: &str) -> Result<String, ClosureError> {
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(answer))]);
    evidence(&exec, None, FROM, TO)
}

#[test]
fn the_answer_has_no_colours_and_does_not_repeat_the_package() {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(
        "/nix/store/a-app\u{1b}[0m\n└───bin/app: …/nix/store/\u{1b}[32;1mb\u{1b}[0m-lib/lib…\n    → /nix/store/b-lib\u{1b}[0m\n",
    ))]);

    let text = evidence(&exec, Some(Path::new("/flake")), FROM, TO).unwrap();
    let calls = runner.calls();

    assert_eq!(
        text,
        "└───bin/app: …/nix/store/b-lib/lib…\n    → /nix/store/b-lib"
    );
    assert_eq!(calls[0].cwd.as_deref(), Some(Path::new("/flake")));
    assert_eq!(calls[0].arg_after("--"), Some(FROM));
}

#[test]
fn a_long_answer_is_cut() {
    let line = "x".repeat(LINE_CHARS * 2);
    let text = ask(&format!("{line}\n").repeat(LINES * 2)).unwrap();

    assert_eq!(text.lines().count(), LINES);
    assert!(text.lines().all(|cut| cut.chars().count() == LINE_CHARS));
}

#[test]
fn no_answer_is_an_error() {
    assert!(matches!(ask(""), Err(ClosureError::NoEvidence)));

    let (_, exec) = ScriptedRunner::answering(vec![Ok(failure("error: path is not valid"))]);
    let gone = evidence(&exec, None, FROM, TO).unwrap_err();
    assert_eq!(gone.to_string(), "error: path is not valid");
}
