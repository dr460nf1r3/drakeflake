use drakeflake_exec::testing::{Call, ScriptedRunner, success};

use super::*;
use crate::login::Login;
use crate::tracked::PullState;

const LOCK: &str = r#"{
  "nodes": {
    "nixpkgs": {
      "locked": {"type": "github", "owner": "NixOS", "repo": "nixpkgs", "rev": "2222222222222222222222222222222222222222"},
      "original": {"type": "github", "owner": "NixOS", "repo": "nixpkgs", "ref": "nixos-unstable"}
    },
    "root": {"inputs": {"nixpkgs": "nixpkgs"}}
  },
  "root": "root",
  "version": 7
}"#;

const TIP: &str = "1111111111111111111111111111111111111111";

/// The channel has the change and the lock does not.
fn github() -> Context {
    let (_, exec) = ScriptedRunner::start(|call: &Call| {
        if call.program == "git" {
            return Ok(success(&format!("{TIP}\trefs/heads/nixos-unstable\n")));
        }

        let status = if call
            .args
            .last()
            .is_some_and(|url| url.to_string_lossy().contains(TIP))
        {
            "behind"
        } else {
            "ahead"
        };

        Ok(success(&format!("{{\"status\":\"{status}\"}}\n200 9 1")))
    });

    exec
}

fn board(dir: &std::path::Path, exec: &Context) -> Board {
    std::fs::write(dir.join("flake.nix"), "{ }").unwrap();
    std::fs::write(dir.join("flake.lock"), LOCK).unwrap();

    let store = Store::at(dir.join("state/pulls.json"));
    Board::open(store, &dir.to_string_lossy(), None, exec).unwrap()
}

fn merged(number: u32) -> Tracked {
    Tracked {
        base: "master".to_owned(),
        default_branch: "master".to_owned(),
        state: PullState::Merged("eb563106a6308e107a5880bbaea2d52af6327e20".parse().unwrap()),
        ..Tracked::new("nixpkgs".to_owned(), Repo::nixpkgs(), number)
    }
}

#[test]
fn an_arrival_is_announced_once() {
    let dir = tempfile::tempdir().unwrap();
    let exec = github();
    let board = board(dir.path(), &exec);
    let login = Login::anonymous();
    board.edit(|pulls| pulls.push(merged(1))).unwrap();

    assert_eq!(board.announce().unwrap(), []);

    board
        .check(Github::new(&exec, &login), Closed::Skip, 7)
        .unwrap();

    assert_eq!(
        board.announce().unwrap(),
        [Arrival {
            pull: "nixpkgs #1".to_owned(),
            input: "nixpkgs".to_owned(),
            branch: "nixos-unstable".to_owned(),
        }]
    );
    assert_eq!(board.announce().unwrap(), []);
}

#[test]
fn a_check_that_ran_meanwhile_does_not_repeat_the_news() {
    let dir = tempfile::tempdir().unwrap();
    let exec = github();
    let board = board(dir.path(), &exec);
    let login = Login::anonymous();
    board.edit(|pulls| pulls.push(merged(1))).unwrap();

    let started = board.load().unwrap().pulls;
    board
        .check(Github::new(&exec, &login), Closed::Skip, 7)
        .unwrap();
    board.announce().unwrap();

    let late = started
        .into_iter()
        .map(|pull| Tracked {
            checked_at: 8,
            ..pull
        })
        .collect();

    let stored = board.store.merge(&board.flake, late).unwrap();

    assert!(stored[0].announced);
}
