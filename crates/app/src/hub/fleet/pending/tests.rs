use std::process::Command;

use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_fleet::NodeStatus;

use super::*;

const OLD: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";
const NEW: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha";

fn run_git(dir: &Path, args: &[&str]) -> String {
    let settings = [
        "-c",
        "user.name=T",
        "-c",
        "user.email=t@example.com",
        "-c",
        "commit.gpgsign=false",
    ];

    let output = Command::new("git")
        .current_dir(dir)
        .args(settings)
        .args(args)
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

fn commit(dir: &Path, subject: &str) -> String {
    run_git(dir, &["commit", "-q", "--allow-empty", "-m", subject]);
    run_git(dir, &["rev-parse", "HEAD"])
}

fn running(revision: &str) -> Reach {
    let sections = format!(
        "@@drakeflake state\nrunning\n@@drakeflake version\n{{\"configurationRevision\":\"{revision}\"}}"
    );

    Reach::Online(Box::new(NodeStatus::from_lines(sections.lines()).unwrap()))
}

fn reach(nodes: &[(&str, &str)]) -> BTreeMap<String, Reach> {
    nodes
        .iter()
        .map(|(name, revision)| ((*name).to_owned(), running(revision)))
        .collect()
}

#[test]
fn a_node_misses_the_commits_after_its_own() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q"]);
    let first = commit(dir.path(), "first");
    commit(dir.path(), "second: with a space");
    let head = commit(dir.path(), "third");

    let found = pending(
        &Context::system(),
        dir.path(),
        &reach(&[
            ("alpha", &first),
            ("beta", &head),
            ("gamma", "0123456789abcdef"),
            ("delta", &format!("{first}-dirty")),
        ]),
    );

    let subjects: Vec<&str> = found["alpha"]
        .commits
        .iter()
        .map(|commit| commit.subject.as_str())
        .collect();

    assert_eq!(found["alpha"].behind, 2);
    assert_eq!(subjects, ["third", "second: with a space"]);
    assert_eq!(found["beta"], Pending::default());
    assert_eq!(found.keys().collect::<Vec<_>>(), ["alpha", "beta"]);
}

#[test]
fn a_node_on_another_branch_runs_commits_the_flake_lacks() {
    let dir = tempfile::tempdir().unwrap();
    run_git(dir.path(), &["init", "-q", "-b", "main"]);
    commit(dir.path(), "first");
    run_git(dir.path(), &["checkout", "-q", "-b", "other"]);
    let other = commit(dir.path(), "only here");
    run_git(dir.path(), &["checkout", "-q", "main"]);

    let found = pending(&Context::system(), dir.path(), &reach(&[("alpha", &other)]));

    assert_eq!((found["alpha"].ahead, found["alpha"].behind), (1, 0));
}

/// The text comes from the node, so an option or a range must never reach git.
#[test]
fn only_a_hash_counts_as_a_commit() {
    for hostile in ["--output=/tmp/x", "HEAD~1", "main", "abc", "4f2c1d0..HEAD"] {
        let Reach::Online(status) = running(hostile) else {
            unreachable!()
        };

        assert_eq!(status.commit(), None, "{hostile}");
    }
}

/// colmena answers with `now` for the folder and with `then` for a commit.
fn colmena(now: &'static str, then: Result<&'static str, &'static str>) -> Context {
    let (_runner, context) = ScriptedRunner::start(move |call: &Call| {
        let json = |path: &str| success(&format!("{{\"alpha\":\"{path}\"}}"));

        Ok(if call.has_arg("rev-parse") {
            success("4f2c1d0abc\n")
        } else if let Some(flake) = call.arg_after("--config") {
            assert!(flake.ends_with("/flake?rev=4f2c1d0abc"), "{flake}");
            then.map_or_else(failure, json)
        } else {
            json(now)
        })
    });

    context
}

fn verdict(context: &Context) -> Option<Effect> {
    let running = BTreeMap::from([("alpha".to_owned(), "4f2c1d0".to_owned())]);

    verdicts(
        &Colmena::new("/stub/colmena".into()),
        context,
        Path::new("/flake"),
        &running,
    )
    .unwrap()
    .remove("alpha")
    .map(|verdict| verdict.effect)
}

#[test]
fn the_same_system_at_both_commits_means_no_change() {
    assert_eq!(verdict(&colmena(NEW, Ok(NEW))), Some(Effect::Same));
    assert_eq!(verdict(&colmena(NEW, Ok(OLD))), Some(Effect::Differs));
}

#[test]
fn a_commit_that_does_not_evaluate_gives_no_verdict() {
    assert_eq!(verdict(&colmena(NEW, Err("error: old syntax"))), None);
}
