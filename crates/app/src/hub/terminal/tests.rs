use drakeflake_render::shell_quote;

use super::*;
use crate::hub::argv::arg;

#[test]
fn quoting() {
    assert_eq!(shell_quote("a b"), "'a b'");
    assert_eq!(shell_quote("it's"), r"'it'\''s'");
    assert_eq!(
        command_line(&[arg("nh"), arg("os"), arg("a b")]),
        "'nh' 'os' 'a b'"
    );
    assert!(wait_after("true").starts_with("true; status=$?;"));
}

#[test]
fn terminal_app_quoting() {
    let script = terminal_app_script(r#"echo "hi" \ it's"#);
    assert!(script.starts_with("tell application \"Terminal\""));
    assert!(script.contains(r#"do script "sh -c 'echo \"hi\" '\\\\' it'\\''s'""#));
}

#[test]
fn no_backslash_is_left_inside_the_quotes_of_the_login_shell() {
    let script = command_line(&[arg("printf"), arg("%s"), arg(r"it's \'a\\b")]);
    let shown = terminal_app_script(&script);
    let (_, rest) = shown.split_once("do script \"").unwrap();
    let (line, _) = rest.split_once("\"\nend tell").unwrap();
    let line = line.replace("\\\"", "\"").replace("\\\\", "\\");

    let mut chars = line.chars();
    let mut quoted = false;

    while let Some(ch) = chars.next() {
        match ch {
            '\'' => quoted = !quoted,
            '\\' if quoted => panic!("fish reads an escape here: {line}"),
            '\\' => {
                chars.next();
            }
            _ => {}
        }
    }

    let output = Command::new("sh").args(["-c", &line]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stdout), r"it's \'a\\b");
}

#[test]
fn empty_words_stay_separate_arguments() {
    assert_eq!(shell_quote(""), "''");
    assert_eq!(
        command_line(&[arg("echo"), arg(""), arg("$HOME")]),
        "'echo' '' '$HOME'"
    );
    assert_eq!(command_line(&[]), "");
}

#[test]
fn an_empty_command_is_not_started() {
    assert!(matches!(
        spawn_detached(&[]),
        Err(LaunchError::EmptyCommand)
    ));
}

#[test]
fn detached_children_are_reaped() {
    let child = Command::new("true").spawn().unwrap();
    let pid = rustix::process::Pid::from_raw(i32::try_from(child.id()).unwrap()).unwrap();
    drakeflake_open::reap(child, "true".to_owned())
        .unwrap()
        .join()
        .unwrap();
    assert!(rustix::process::test_kill_process(pid).is_err());
}

#[test]
fn the_closing_prompt_works_in_a_posix_shell() {
    use std::io::Write as _;
    use std::process::{Command, Stdio};

    let script = wait_after("false");
    assert!(
        !script.contains("read -r -p"),
        "dash has no read -p: {script}"
    );

    let mut child = Command::new("sh")
        .args(["-c", &script])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    child.stdin.take().unwrap().write_all(b"\n").unwrap();
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "\nFailed (exit 1).\nPress Enter to close."
    );
}
