use drakeflake_config::Nix as Saved;
use drakeflake_exec::testing::{Call, ScriptedRunner, clone_in, commit, failure, success};

use super::*;

const BEHIND: &str = "# branch.head main\n# branch.upstream origin/main\n# branch.ab +0 -2\n";

fn config(flake: &str) -> Config {
    let mut config = Config::default();
    config.targets.set_active_nix(Saved {
        flake_path: flake.to_owned(),
        ..Saved::default()
    });
    config
}

fn offline(call: &Call) -> Captured {
    if call.has_arg("--show-prefix") {
        success("true\n\n.git/FETCH_HEAD\n")
    } else if call.has_arg("status") {
        success(BEHIND)
    } else if call.has_arg("core.sshCommand") {
        success("ssh -i /keys/flake\n")
    } else if call.has_arg("config") {
        success("origin\n")
    } else {
        failure("offline")
    }
}

#[test]
fn a_new_commit_is_news_once() {
    let dir = tempfile::tempdir().unwrap();
    let (theirs, flake) = clone_in(dir.path());
    let config = config(flake.to_str().unwrap());
    let check = |ask| check_remote(&Nix::system(), &config, ask);

    let quiet = check(Ask::WhenDue);
    assert!(quiet.tried && quiet.news.is_none() && quiet.state.0.is_empty());

    commit(&theirs, "nix/flake.nix", "second");
    let unasked = check(Ask::Never);
    assert!(!unasked.tried && unasked.state.0.is_empty());

    let first = check(Ask::WhenDue);
    assert_eq!(
        first.news.unwrap().1,
        "1 new commit on origin/main. Open DrakeFlake → History to pull them."
    );

    let again = check(Ask::WhenDue);
    assert_eq!(again.state, first.state);
    assert!(again.news.is_none());

    commit(&theirs, "nix/flake.nix", "third");
    let more = check(Ask::WhenDue).news.unwrap().1;
    assert!(more.starts_with("2 new commits on origin/main."), "{more}");

    let kept = std::fs::read_to_string(flake.join("flake.nix")).unwrap();
    assert_eq!(kept, "first", "the tray never pulls");
}

#[test]
fn the_fetch_never_asks_and_runs_no_hook() {
    let dir = tempfile::tempdir().unwrap();
    let (runner, exec) = ScriptedRunner::start(|call| Ok(offline(call)));
    let config = config(dir.path().to_str().unwrap());

    let found = check_remote(&Nix::new(exec), &config, Ask::WhenDue);
    assert!(found.news.is_none(), "a failed fetch is no news");
    assert_eq!(found.state.0[0].commits, 2);

    let calls = runner.calls();
    let fetch = calls.iter().find(|call| call.has_arg("fetch")).unwrap();
    let env = |name: &str| {
        let (_, value) = fetch.env.iter().find(|(key, _)| key == name).unwrap();
        value.to_str().unwrap()
    };

    assert!(fetch.has_arg("core.hooksPath=/dev/null"));
    assert_eq!(fetch.arg_after("--"), Some("origin"));
    assert_eq!(fetch.timeout, FETCH_TIMEOUT);
    assert_eq!(env("GIT_TERMINAL_PROMPT"), "0");
    assert_eq!(env("SSH_ASKPASS_REQUIRE"), "never");
    assert_eq!(env("GIT_ASKPASS"), "");
    assert!(env(SSH_VAR).ends_with(" -oBatchMode=yes"));

    if var_os(SSH_VAR).is_none() {
        assert_eq!(env(SSH_VAR), "ssh -i /keys/flake -oBatchMode=yes");
    }
}

#[test]
fn a_remote_flake_runs_nothing() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(failure("unexpected")));
    let config = config("github:example/flake");
    let found = check_remote(&Nix::new(exec), &config, Ask::WhenDue);

    assert!(!found.tried && found.state.0.is_empty());
    assert!(runner.calls().is_empty());
}
