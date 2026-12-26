use std::path::Path;

use drakeflake_exec::Context;
use drakeflake_exec::testing::{commit, run_git};

use super::*;

fn repository(dir: &Path) {
    std::fs::create_dir_all(dir.join("nix")).unwrap();
    run_git(dir, &["init", "-q", "-b", "main"]);
    commit(dir, "nix/a.nix", "first");
}

#[test]
fn a_commit_is_described_by_its_parents_files_and_body() {
    let dir = tempfile::tempdir().unwrap();
    repository(dir.path());
    std::fs::write(dir.path().join("nix/ä b.nix"), "new").unwrap();
    run_git(dir.path(), &["add", "-A"]);
    run_git(
        dir.path(),
        &["commit", "-qm", "second", "-m", "- a line\n- more"],
    );

    let context = Context::system();
    let flake = dir.path().join("nix");
    let repository = Repository::at(&context, &flake);

    assert_eq!(repository.parents_of("HEAD"), Some(1));
    assert_eq!(repository.parents_of("HEAD^"), Some(0));
    assert_eq!(repository.parents_of("0123456789"), None);
    assert_eq!(repository.files_of("HEAD").unwrap(), ["nix/ä b.nix"]);
    assert_eq!(repository.text_at("HEAD", "nix/ä b.nix"), "new");
    assert_eq!(repository.text_at("HEAD^", "nix/ä b.nix"), "");
    assert_eq!(repository.body_of("HEAD").unwrap(), "- a line\n- more");
    assert_eq!(repository.hashes_since("HEAD^").unwrap().len(), 1);
}

#[test]
fn uncommitted_changes_say_whether_they_are_staged() {
    let dir = tempfile::tempdir().unwrap();
    repository(dir.path());
    commit(dir.path(), "nix/b.nix", "second");
    std::fs::write(dir.path().join("nix/a.nix"), "mine").unwrap();
    std::fs::write(dir.path().join("nix/b.nix"), "mine").unwrap();
    std::fs::write(dir.path().join("nix/c.nix"), "mine").unwrap();
    std::fs::write(dir.path().join("nix/d.nix"), "mine").unwrap();
    run_git(dir.path(), &["add", "nix/b.nix"]);
    run_git(dir.path(), &["add", "--intent-to-add", "nix/d.nix"]);

    let context = Context::system();
    let found = Repository::at(&context, dir.path()).uncommitted().unwrap();
    let found: Vec<_> = found
        .iter()
        .map(|change| (change.file.as_str(), change.staged))
        .collect();

    assert_eq!(
        found,
        [
            ("nix/a.nix", false),
            ("nix/b.nix", true),
            ("nix/d.nix", true),
            ("nix/c.nix", false)
        ]
    );
}

#[test]
fn a_revert_that_waits_is_seen() {
    let dir = tempfile::tempdir().unwrap();
    repository(dir.path());
    commit(dir.path(), "nix/a.nix", "second");
    commit(dir.path(), "nix/a.nix", "third");

    let context = Context::system();
    let flake = dir.path().join("nix");
    let repository = Repository::at(&context, &flake);
    assert_eq!(repository.is_unfinished(), Some(false));

    let stopped = context.command(
        "git",
        [
            "-C",
            flake.to_str().unwrap(),
            "revert",
            "--no-edit",
            "HEAD^",
        ],
        core::time::Duration::from_secs(20),
    );

    assert!(stopped.is_ok_and(|stopped| !stopped.success()));
    assert_eq!(repository.is_unfinished(), Some(true));
    assert_eq!(repository.conflicts(), ["nix/a.nix"]);
}

#[test]
fn nothing_is_known_outside_of_a_repository() {
    let dir = tempfile::tempdir().unwrap();
    let context = Context::system();
    let repository = Repository::at(&context, dir.path());

    assert_eq!(repository.uncommitted(), None);
    assert_eq!(repository.is_unfinished(), None);
    assert_eq!(repository.files_of("HEAD"), None);
}
