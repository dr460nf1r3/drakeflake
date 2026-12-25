use core::cell::RefCell;
use std::path::Path;

use drakeflake_config::Nix;
use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_pulls::{PullState, Repo, Tracked};

use super::*;

const LOCK: &str = r#"{
  "nodes": {
    "tool": {
      "locked": {"type": "github", "owner": "a", "repo": "tool", "rev": "2222222222222222222222222222222222222222"},
      "original": {"type": "github", "owner": "a", "repo": "tool"}
    },
    "root": {"inputs": {"tool": "tool"}}
  },
  "root": "root",
  "version": 7
}"#;

const TRAY: Task = Task {
    ask: Ask::WhenDue,
    news: News::Take,
};

fn arrival(number: u32) -> Arrival {
    Arrival {
        pull: format!("nixpkgs #{number}"),
        input: "nixpkgs".to_owned(),
        branch: "nixos-unstable".to_owned(),
    }
}

fn target(dir: &Path) -> SavedTarget {
    std::fs::write(dir.join("flake.nix"), "{ }").unwrap();
    std::fs::write(dir.join("flake.lock"), LOCK).unwrap();

    SavedTarget::from(Nix {
        flake_path: dir.to_string_lossy().into_owned(),
        host: Some("alpha".into()),
        kind: None,
        managed_path: None,
    })
}

fn merged() -> Tracked {
    let repo: Repo = "a/tool".parse().unwrap();

    Tracked {
        base: "main".to_owned(),
        default_branch: "main".to_owned(),
        state: PullState::Merged("eb563106a6308e107a5880bbaea2d52af6327e20".parse().unwrap()),
        ..Tracked::new("tool".to_owned(), repo, 5)
    }
}

fn track(store: &Store, target: &SavedTarget) {
    let dir = drakeflake_flake::local_flake_dir(&target.nix.flake_path).unwrap();
    store
        .update(&dir.to_string_lossy(), |pulls| pulls.push(merged()))
        .unwrap();
}

#[test]
fn without_tracked_pull_requests_nothing_runs() {
    let dir = tempfile::tempdir().unwrap();
    let target = target(dir.path());
    let settings = PullRequests::default();
    let (runner, exec) = ScriptedRunner::start(|_| Ok(failure("unexpected")));

    let round = round_in(
        Store::at(dir.path().join("pulls.json")),
        &exec,
        &target,
        &settings,
        TRAY,
    )
    .unwrap();

    assert!(!round.asked && runner.calls().is_empty());
}

#[test]
fn a_round_reports_what_an_update_brings_once() {
    let dir = tempfile::tempdir().unwrap();
    let target = target(dir.path());
    let settings = PullRequests::default();
    let store = Store::at(dir.path().join("pulls.json"));
    track(&store, &target);

    let (runner, exec) =
        ScriptedRunner::start(|_: &Call| Ok(success("{\"status\":\"ahead\"}\n200 9 1")));

    let first = round_in(store.clone(), &exec, &target, &settings, TRAY).unwrap();

    assert!(first.asked);
    assert_eq!(first.news.len(), 1);
    assert_eq!(
        first.state.notes(),
        ["Pull request tool #5: update tool to get it"]
    );

    let requests = || {
        let calls = runner.calls();
        calls.iter().filter(|call| call.program == "curl").count()
    };

    let asked = requests();
    assert!(asked > 0);

    let second = round_in(store, &exec, &target, &settings, TRAY).unwrap();

    assert!(!second.asked && second.news.is_empty());
    assert_eq!(second.state, first.state);
    assert_eq!(requests(), asked);
}

#[test]
fn a_one_off_check_leaves_the_news_to_the_tray() {
    let dir = tempfile::tempdir().unwrap();
    let target = target(dir.path());
    let settings = PullRequests::default();
    let store = Store::at(dir.path().join("pulls.json"));
    track(&store, &target);

    let (_, exec) =
        ScriptedRunner::start(|_: &Call| Ok(success("{\"status\":\"ahead\"}\n200 9 1")));

    let once = Task {
        news: News::Leave,
        ..TRAY
    };

    let first = round_in(store.clone(), &exec, &target, &settings, once).unwrap();
    assert_eq!(first.news, []);
    assert_eq!(first.state.waiting.len(), 1);

    let tray = round_in(store, &exec, &target, &settings, TRAY).unwrap();
    assert_eq!(tray.news.len(), 1);
}

#[test]
fn several_arrivals_share_one_notification() {
    let sent = RefCell::new(Vec::new());
    let notify = |summary: &str, body: &str| {
        sent.borrow_mut()
            .push((summary.to_owned(), body.to_owned()));
    };

    report_pulls(&[], notify);
    report_pulls(&[arrival(1)], notify);
    report_pulls(&(1..=8).map(arrival).collect::<Vec<_>>(), notify);

    let sent = sent.into_inner();

    assert_eq!(
        sent[0],
        (
            "nixpkgs #1 reached nixos-unstable".to_owned(),
            "Your next update of nixpkgs brings it.".to_owned()
        )
    );
    assert_eq!(sent[1].0, "8 pull requests are ready");
    assert!(sent[1].1.ends_with("\nand 2 more pull requests"));
    assert_eq!(sent.len(), 2);
}

#[test]
fn an_arrival_names_its_flake_when_there_are_several() {
    let round = || Round {
        state: PullsState {
            waiting: vec![arrival(1)],
        },
        news: vec![arrival(1)],
        ..Round::default()
    };

    let mut all = Round::default();

    all.add(None, round());
    all.add(Some(&"Servers".parse().unwrap()), round());

    assert_eq!(
        all.state.notes(),
        [
            "Pull request nixpkgs #1: update nixpkgs to get it",
            "Pull request nixpkgs #1: update nixpkgs of Servers to get it",
        ]
    );
    assert_eq!(all.news[1].input, "nixpkgs of Servers");
}
