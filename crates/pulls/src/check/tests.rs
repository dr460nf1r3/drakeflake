use std::sync::Arc;

use drakeflake_exec::Context;
use drakeflake_exec::testing::{Call, ScriptedRunner, failure, success};
use drakeflake_flake::lock::{InputKind, LockedInput};
use drakeflake_request::RequestError;

use super::*;
use crate::login::Login;

const MERGE: &str = "eb563106a6308e107a5880bbaea2d52af6327e20";
const TIP: &str = "1111111111111111111111111111111111111111";
const LOCKED: &str = "2222222222222222222222222222222222222222";
const RUNNING: &str = "3333333333333333333333333333333333333333";

fn pull(number: u32, state: PullState) -> Tracked {
    Tracked {
        input: "nixpkgs".to_owned(),
        repo: Repo::nixpkgs(),
        number,
        title: "old title".to_owned(),
        base: "master".to_owned(),
        default_branch: "master".to_owned(),
        state,
        answers: BTreeMap::new(),
        checked_at: 0,
        announced: false,
    }
}

fn merged() -> PullState {
    PullState::Merged(MERGE.parse().unwrap())
}

fn sources(locked: &str) -> Sources {
    let nixpkgs = LockedInput {
        name: "nixpkgs".to_owned(),
        kind: InputKind::Github,
        reference: Some("nixos-unstable".to_owned()),
        rev: Some(locked.to_owned()),
        web_url: Some("https://github.com/NixOS/nixpkgs".to_owned()),
        ..LockedInput::default()
    };

    Sources::new(&[nixpkgs], RUNNING.parse().ok().as_ref())
}

fn check(exec: &Context, pulls: &mut [Tracked], locked: &str, now: i64) -> Checked {
    check_all(
        Github::new(exec, &Login::anonymous()),
        pulls,
        &sources(locked),
        Closed::Skip,
        now,
    )
}

/// GitHub with `having` as the revisions that hold the merge commit. Every pull request is merged.
fn github(having: &'static [&str]) -> (Arc<ScriptedRunner>, Context) {
    ScriptedRunner::start(move |call: &Call| {
        if call.program == "git" {
            return Ok(success(&format!("{TIP}\trefs/heads/nixos-unstable\n")));
        }

        let url = call.args.last().unwrap().to_string_lossy();

        if url.contains("/pulls/404") {
            return Ok(success("{}\n404 50 1"));
        }

        if url.contains("/pulls/") {
            return Ok(success(&format!(
                "{{\"title\":\"new title\",\"state\":\"closed\",\"merged\":true,\"merge_commit_sha\":\"{MERGE}\",\"base\":{{\"ref\":\"master\",\"repo\":{{\"default_branch\":\"master\"}}}}}}\n200 50 1"
            )));
        }

        let status = if having.iter().any(|rev| url.contains(rev)) {
            "behind"
        } else {
            "ahead"
        };

        Ok(success(&format!("{{\"status\":\"{status}\"}}\n200 50 1")))
    })
}

#[test]
fn a_check_goes_to_the_first_step_that_is_not_reached() {
    let (runner, exec) = github(&[TIP]);
    let mut pulls = [pull(1, PullState::Open)];
    let checked = check(&exec, &mut pulls, LOCKED, 7);

    assert!(checked.failed.is_empty() && checked.stopped.is_none());
    assert_eq!(pulls[0].title, "new title");
    assert_eq!(pulls[0].checked_at, 7);
    assert!(pulls[0].answers[&Step::Channel].contained);
    assert!(!pulls[0].answers[&Step::Lock].contained);
    assert!(!pulls[0].answers.contains_key(&Step::Running));
    assert_eq!(runner.calls().len(), 4);
}

#[test]
fn nothing_is_asked_twice_about_the_same_revision() {
    let (_, exec) = github(&[TIP]);
    let mut pulls = [pull(1, merged())];
    check(&exec, &mut pulls, LOCKED, 7);

    let (runner, again) = github(&[TIP]);
    check(&again, &mut pulls, LOCKED, 8);

    assert!(runner.calls().is_empty());
    assert_eq!(pulls[0].answers[&Step::Lock].at, 7);

    // An update to the channel's own tip needs no request either.
    check(&again, &mut pulls, TIP, 9);

    assert!(pulls[0].answers[&Step::Lock].contained);
    assert_eq!(runner.calls().len(), 1);
}

#[test]
fn an_answer_of_another_branch_is_replaced_without_a_request() {
    let (_, exec) = github(&[TIP]);
    let mut pulls = [pull(1, merged())];
    check(&exec, &mut pulls, LOCKED, 7);
    pulls[0].answers.get_mut(&Step::Channel).unwrap().branch = Some("nixos-26.11".to_owned());

    let (runner, again) = github(&[TIP]);
    check(&again, &mut pulls, LOCKED, 8);

    let channel = &pulls[0].answers[&Step::Channel];
    assert_eq!(channel.branch.as_deref(), Some("nixos-unstable"));
    assert!(channel.contained);
    assert_eq!(runner.calls().len(), 1, "only the tip is read");
}

#[test]
fn a_closed_pull_request_and_a_lost_input_cost_nothing() {
    let (runner, exec) = github(&[]);
    let mut lost = pull(2, PullState::Open);
    lost.input = "gone".to_owned();
    let mut pulls = [pull(1, PullState::Closed), lost];

    check(&exec, &mut pulls, LOCKED, 7);

    assert!(runner.calls().is_empty());
    assert_eq!(pulls[1].checked_at, 0);
}

#[test]
fn a_closed_pull_request_is_asked_about_when_the_user_wants_it() {
    let (_, exec) = github(&[]);
    let mut pulls = [pull(1, PullState::Closed)];

    check_all(
        Github::new(&exec, &Login::anonymous()),
        &mut pulls,
        &sources(LOCKED),
        Closed::Ask,
        7,
    );

    assert_eq!(pulls[0].state, merged());
}

#[test]
fn one_missing_pull_request_does_not_stop_the_others() {
    let (_, exec) = github(&[]);
    let mut pulls = [pull(404, PullState::Open), pull(1, PullState::Open)];
    let checked = check(&exec, &mut pulls, LOCKED, 7);

    assert!(matches!(
        checked.failed.as_slice(),
        [(_, 404, GithubError::NotFound)]
    ));
    assert!(pulls[1].merge_commit().is_some());
}

#[test]
fn the_request_limit_ends_the_round() {
    let (runner, exec) = ScriptedRunner::start(|_| Ok(success("{}\n403 0 99")));
    let mut pulls = [pull(1, PullState::Open), pull(2, PullState::Open)];
    let checked = check(&exec, &mut pulls, LOCKED, 7);

    assert!(matches!(
        checked.stopped,
        Some(GithubError::LimitReached(Some(99)))
    ));
    assert_eq!(runner.calls().len(), 1);
}

#[test]
fn an_unreachable_channel_list_keeps_what_was_known() {
    let (_, exec) = ScriptedRunner::start(|_| Ok(failure("fatal: no network")));
    let mut pulls = [pull(1, merged())];
    let checked = check(&exec, &mut pulls, LOCKED, 7);

    assert!(matches!(
        checked.stopped,
        Some(GithubError::Request(RequestError::Failed(_)))
    ));
    assert_eq!(pulls[0], pull(1, merged()));
}

#[test]
fn only_an_answered_pull_request_counts_as_checked() {
    let (_, exec) = ScriptedRunner::start(|call: &Call| {
        let url = call.args.last().unwrap().to_string_lossy();

        Ok(success(if url.contains("/pulls/404") {
            "{}\n404 50 1"
        } else {
            r#"{"title":"dropped","state":"closed","merged":false,"merge_commit_sha":null,"base":{"ref":"master","repo":{"default_branch":"master"}}}
200 50 1"#
        }))
    });

    let mut pulls = [pull(1, PullState::Open), pull(404, PullState::Open)];
    let checked = check(&exec, &mut pulls, LOCKED, 7);

    assert_eq!(pulls[0].state, PullState::Closed);
    assert_eq!(pulls[0].checked_at, 7);
    assert_eq!(checked.failed.len(), 1);
    assert_eq!(pulls[1].checked_at, 0);
}
