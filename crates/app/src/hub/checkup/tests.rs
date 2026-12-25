use drakeflake_checkup::FLAKE_FILE;
use drakeflake_exec::testing::{ScriptedRunner, failure, success};
use drakeflake_validate::Site;

use super::*;
use crate::hub::test_support::local_target;

const FLAKE: &str = r#"{
  inputs.used.url = "github:a/used";
  inputs.spare.url = "github:a/spare";
  outputs = { ... }: { };
}
"#;

const LOCK: &str = r#"{
  "nodes": {
    "root": { "inputs": { "used": "used", "spare": "spare" } },
    "used": { "locked": { "type": "github", "owner": "a", "repo": "used", "rev": "1" }, "original": { "type": "github", "owner": "a", "repo": "used" } },
    "spare": { "locked": { "type": "github", "owner": "a", "repo": "spare", "rev": "2" }, "original": { "type": "github", "owner": "a", "repo": "spare" } }
  },
  "root": "root",
  "version": 7
}"#;

fn flake() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("flake.nix"), FLAKE).unwrap();
    std::fs::write(dir.path().join("flake.lock"), LOCK).unwrap();
    dir
}

/// Everything fails except what `answer` knows.
fn check(dir: &Path, installed: &[Tool], answer: &'static str) -> Checkup {
    let (_runner, exec) = ScriptedRunner::start(move |call| {
        Ok(if call.program == Tool::Deadnix.name() {
            success(answer)
        } else {
            failure("no")
        })
    });

    checkup(&exec, local_target(dir), dir.to_owned(), installed, &[]).unwrap()
}

#[test]
fn a_generated_file_uses_inputs_but_is_not_checked_itself() {
    let dir = flake();
    std::fs::write(
        dir.path().join("drakeflake.nix"),
        format!(
            "{}{{ inputs, ... }}: {{ a = inputs.used; }}\n",
            drakeflake_plan::HEADER
        ),
    )
    .unwrap();

    let (runner, exec) = ScriptedRunner::start(|call| {
        Ok(if call.program == Tool::Deadnix.name() {
            success("")
        } else {
            failure("no git repository")
        })
    });

    let found = checkup(
        &exec,
        local_target(dir.path()),
        dir.path().to_owned(),
        &[Tool::Deadnix],
        &[],
    )
    .unwrap();

    assert_eq!(found.findings.len(), 1);
    assert_eq!(found.findings[0].text, "spare");
    assert_eq!(found.missing, [Tool::Statix]);

    let calls = runner.calls();
    let deadnix = calls
        .iter()
        .find(|call| call.program == Tool::Deadnix.name())
        .unwrap();

    assert!(deadnix.has_arg("flake.nix"));
    assert!(!deadnix.has_arg("drakeflake.nix"));
}

#[test]
fn a_tool_that_fails_does_not_hide_the_other_findings() {
    let dir = flake();
    let found = check(dir.path(), &Tool::ALL, "no json");

    assert_eq!(found.findings.len(), 2);
    assert_eq!(found.problems.len(), 2);
    assert!(found.problems[0].contains("deadnix"));
    assert_eq!(found.problems[1], "statix: no");
}

#[test]
fn findings_are_sorted_by_kind_and_place() {
    let dir = flake();
    let found = check(
        dir.path(),
        &[Tool::Deadnix],
        r#"{"file":"flake.nix","results":[{"line":4,"column":1,"message":"b"},{"line":1,"column":1,"message":"a"}]}"#,
    );

    let texts: Vec<&str> = found.findings.iter().map(|it| it.text.as_str()).collect();
    assert_eq!(texts, ["used", "spare", "a", "b"]);
    assert_eq!(found.findings[2].site, Site { line: 1, column: 1 });
}

#[test]
fn the_fixes_of_a_file_become_one_change() {
    let dir = flake();
    let (_runner, exec) = ScriptedRunner::start(|_| Ok(success("--- a\n+++ b\n@@ -1 +1 @@\n")));
    let remove = |input: &str| (FLAKE_FILE.to_owned(), Fix::RemoveInput(input.to_owned()));

    let changes = planned(
        &exec,
        dir.path(),
        vec![
            remove("used"),
            remove("spare"),
            ("gone.nix".to_owned(), Fix::DeadCode),
        ],
    )
    .unwrap();

    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].before, FLAKE);
    assert_eq!(changes[0].diff, "@@ -1 +1 @@\n");
    assert!(!changes[0].after.contains("used"));
    assert!(!changes[0].after.contains("spare"));

    planned(
        &exec,
        dir.path(),
        vec![("gone.nix".to_owned(), Fix::DeadCode)],
    )
    .unwrap_err();
}
