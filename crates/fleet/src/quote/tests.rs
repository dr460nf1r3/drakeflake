use std::process::Command;

use drakeflake_render::shell_quote;

use super::*;

/// What a POSIX shell makes of `line`: one output line per word it sees.
fn words_seen_by_sh(line: &str) -> Vec<String> {
    let output = Command::new("sh")
        .args(["-c", &format!("printf '%s\\n' {line}")])
        .output()
        .unwrap();

    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn plain_word_is_wrapped() {
    assert_eq!(shell_quote("alpha"), "'alpha'");
    assert_eq!(shell_quote(""), "''");
}

#[test]
fn single_quote_is_closed_escaped_and_reopened() {
    assert_eq!(shell_quote("it's"), r"'it'\''s'");
}

#[test]
fn hostile_words_reach_the_shell_unchanged() {
    let words = [
        "a b", "$(id)", "`id`", "'; id; '", "\"x\"", "$HOME", "*", "\\n", "--",
    ];

    let line = remote_command(words);

    assert_eq!(words_seen_by_sh(&line), words);
}

#[test]
fn a_quoted_script_runs_with_its_arguments() {
    let script = "printf '%s|' \"$1\" \"$2\"\nexit 0";
    let line = remote_command(["sh", "-c", script, "drakeflake", "x y", "it's"]);

    let output = Command::new("sh").args(["-c", &line]).output().unwrap();

    assert_eq!(String::from_utf8(output.stdout).unwrap(), "x y|it's|");
}
