use drakeflake_exec::Context;
use drakeflake_exec::testing::{clone_in, commit, run_git};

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
    let repository = Repository::at(&context, &flake);
    let found = repository.commits(Commits::OfFolder).unwrap();
    let subjects: Vec<&str> = found.iter().map(|found| found.subject.as_str()).collect();

    assert_eq!(subjects, ["second:\twith a tab", "first"]);
    assert!(found[0].date > 1_600_000_000);

    let first = &found[1];
    assert_eq!(repository.commit(&first.short).as_ref(), Some(&first.hash));
    assert_eq!(repository.commit("0123456789abcdef"), None);

    let later = repository.commits(Commits::Since(&first.hash)).unwrap();
    assert_eq!(later.len(), 2);
}

#[test]
fn commits_need_a_repository_and_an_upstream() {
    let dir = tempfile::tempdir().unwrap();
    let context = Context::system();
    let repository = Repository::at(&context, dir.path());
    assert_eq!(repository.commits(Commits::OfFolder), None);

    run_git(dir.path(), &["init", "-q"]);
    commit(dir.path(), "flake.nix", "first");
    assert_eq!(repository.commits(Commits::Incoming), None);
}

#[test]
fn a_commit_is_counted_from_the_checked_out_one() {
    let dir = tempfile::tempdir().unwrap();
    let (theirs, mine) = clone_in(dir.path());
    commit(&theirs, "nix/flake.nix", "second");
    commit(&theirs, "nix/flake.nix", "third");
    run_git(&mine, &["fetch", "-q"]);
    commit(&mine, "mine.nix", "mine");

    let context = Context::system();
    let distance = Repository::at(&context, &mine).distance_of("origin/main");
    assert_eq!(
        distance,
        Some(Distance {
            ahead: 2,
            behind: 1,
        })
    );
}
