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

fn arrival(number: u32) -> Arrival {
    Arrival {
        pull: format!("nixpkgs #{number}"),
        input: "nixpkgs".to_owned(),
        branch: "nixos-unstable".to_owned(),
    }
}

fn config(dir: &Path) -> Config {
    std::fs::write(dir.join("flake.nix"), "{ }").unwrap();
    std::fs::write(dir.join("flake.lock"), LOCK).unwrap();

    Config {
        nix: Nix {
            flake_path: dir.to_string_lossy().into_owned(),
            host: Some("alpha".into()),
            managed_path: None,
        },
        ..Config::default()
    }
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

fn track(store: &Store, config: &Config) {
    let dir = drakeflake_flake::local_flake_dir(&config.nix.flake_path).unwrap();
    store
        .update(&dir.to_string_lossy(), |pulls| pulls.push(merged()))
        .unwrap();
}

#[test]
fn without_tracked_pull_requests_nothing_runs() {
    let dir = tempfile::tempdir().unwrap();
    let config = config(dir.path());
    let (runner, exec) = ScriptedRunner::start(|_| Ok(failure("unexpected")));

    let round = round_in(
        Store::at(dir.path().join("pulls.json")),
        &exec,
        &config,
        Ask::WhenDue,
    )
    .unwrap();

    assert!(!round.asked && runner.calls().is_empty());
}

#[test]
fn a_round_reports_what_an_update_brings_once() {
    let dir = tempfile::tempdir().unwrap();
    let config = config(dir.path());
    let store = Store::at(dir.path().join("pulls.json"));
    track(&store, &config);

    let (runner, exec) =
        ScriptedRunner::start(|_: &Call| Ok(success("{\"status\":\"ahead\"}\n200 9 1")));

    let first = round_in(store.clone(), &exec, &config, Ask::WhenDue).unwrap();

    assert!(first.asked);
    assert_eq!(first.news.len(), 1);
    assert_eq!(
        first.state.notes(),
        ["Pull request tool #5: update tool to get it"]
    );

    let asked = runner.calls().len();
    let second = round_in(store, &exec, &config, Ask::WhenDue).unwrap();

    assert!(!second.asked && second.news.is_empty());
    assert_eq!(second.state, first.state);
    assert_eq!(runner.calls().len(), asked);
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
