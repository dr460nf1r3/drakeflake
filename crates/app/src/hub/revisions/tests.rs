use drakeflake_exec::testing::{commit, run_git};

use super::*;

#[test]
fn the_commits_of_the_flake_folder_come_newest_first() {
    let dir = tempfile::tempdir().unwrap();
    let flake = dir.path().join("my flake");
    std::fs::create_dir_all(&flake).unwrap();
    run_git(dir.path(), &["init", "-q"]);
    commit(&flake, "flake.nix", "first");
    commit(dir.path(), "notes", "elsewhere");
    commit(&flake, "flake.nix", "second:\twith a tab");

    let context = Context::system();
    let found = revisions(&context, &flake).unwrap();
    let subjects: Vec<&str> = found.iter().map(|found| found.subject.as_str()).collect();

    assert_eq!(subjects, ["second:\twith a tab", "first"]);
    assert!(found[0].date > 1_600_000_000);

    let short: String = found[1].hash.chars().take(8).collect();
    let reference = flake_at(&context, &flake, &short).unwrap();

    assert!(
        reference.ends_with(&format!("?dir=my%20flake&rev={}", found[1].hash)),
        "{reference}"
    );
    assert_eq!(flake_at(&context, &flake, "0123456789abcdef"), None);
}

#[test]
fn a_folder_without_git_has_no_commits() {
    let dir = tempfile::tempdir().unwrap();

    assert_eq!(revisions(&Context::system(), dir.path()), None);
}

#[test]
fn a_branch_without_an_upstream_has_no_incoming_commits() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    commit(dir.path(), "flake.nix", "first");

    assert_eq!(incoming(&Context::system(), dir.path()), None);
}
