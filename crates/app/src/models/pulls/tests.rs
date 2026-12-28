mod recorded;

use drakeflake_config::{Config, PullCheck, PullRequests};
use drakeflake_exec::unix_now;
use drakeflake_flake::lock::{InputKind, LockedInput};
use drakeflake_pulls::PullState;

use super::*;
use crate::models::config::SaveTo;
use crate::startup::Overrides;

const MERGE: &str = "eb563106a6308e107a5880bbaea2d52af6327e20";

fn sources(reference: &str) -> Sources {
    Sources::new(
        &[LockedInput {
            name: "nixpkgs".to_owned(),
            kind: InputKind::Github,
            reference: Some(reference.to_owned()),
            rev: Some("2222222222222222222222222222222222222222".to_owned()),
            web_url: Some("https://github.com/NixOS/nixpkgs".to_owned()),
            ..LockedInput::default()
        }],
        None,
    )
}

fn merged(number: u32) -> Tracked {
    Tracked {
        title: "firefox: update".to_owned(),
        base: "master".to_owned(),
        default_branch: "master".to_owned(),
        state: PullState::Merged(MERGE.parse().unwrap()),
        ..Tracked::new("nixpkgs".to_owned(), Repo::nixpkgs(), number)
    }
}

fn shown(reference: &str, pulls: Vec<Tracked>) -> PullsModel {
    let mut model = PullsModel::default();
    model.handle(PullsMsg::Shown {
        sources: sources(reference),
        pulls,
        set_aside: None,
    });

    model
}

#[test]
fn a_row_names_the_steps_to_go() {
    let model = shown("nixos-unstable", vec![merged(1), merged(2)]);
    let rows = model.pulls();

    assert_eq!(rows[0]["number"], 2_i32);
    assert_eq!(rows[0]["url"], "https://github.com/NixOS/nixpkgs/pull/2");
    assert_eq!(
        rows[0]["steps"],
        json!([
            {"step": "merged", "branch": "", "reached": true, "at": 0_i32},
            {"step": "channel", "branch": "nixos-unstable", "reached": false, "at": 0_i32},
            {"step": "lock", "branch": "", "reached": false, "at": 0_i32},
        ])
    );
    assert_eq!(rows[0]["note"], Value::Null);
}

#[test]
fn a_row_says_why_an_update_never_brings_it() {
    let other = shown("nixos-26.11", vec![merged(1)]);
    assert_eq!(
        other.pulls()[0]["note"],
        json!({"kind": "other-branch", "base": "master", "follows": "nixos-26.11"})
    );

    let mut lost = merged(1);
    lost.input = "gone".to_owned();
    let gone = shown("nixos-unstable", vec![lost]);
    assert_eq!(gone.pulls()[0]["note"]["kind"], "no-input");
}

#[test]
fn the_limit_is_shown_until_a_check_works_again() {
    let mut model = PullsModel::default();
    let check = |asked: &mut PullsModel, checked| {
        let reply = asked.checking.pretend((), Ok(checked));
        asked.handle(PullsMsg::Checked(reply));
    };

    check(
        &mut model,
        Checked {
            failed: Vec::new(),
            stopped: Some(GithubError::LimitReached(Some(99))),
            login_problem: None,
        },
    );

    assert!(!model.checking());
    assert_eq!(model.limited_until, 99);

    check(&mut model, Checked::default());

    assert_eq!(model.limited_until, 0);
    assert_eq!(model.problem, "");
}

#[test]
fn an_unreadable_address_never_starts_a_request() {
    let mut model = shown("nixos-unstable", Vec::new());

    model.add("gitlab.com/a/b".to_owned(), String::new());

    assert!(!model.adding());
    assert!(model.add_error().starts_with("Enter a number"));
    assert_eq!(model.inputs_for("5".to_owned()), json!(["nixpkgs"]));
    assert_eq!(model.inputs_for("a/b#5".to_owned()), json!([]));
}

fn with_check(check: PullCheck, pulls: Vec<Tracked>) -> PullsModel {
    let config = Config {
        pull_requests: PullRequests {
            check,
            ..PullRequests::default()
        },
        ..Config::default()
    };

    let mut model = shown("nixos-unstable", pulls);
    model.config = Rc::new(SavedConfig::new(
        Arc::clone(&model.hub),
        config,
        Overrides::default(),
        SaveTo::File(PathBuf::from("/nonexistent/config.toml")),
    ));

    model
}

#[test]
fn a_check_waits_for_the_interval_and_for_a_reason() {
    let due = |check, pulls| with_check(check, pulls).start_if_due();

    let closed = Tracked {
        state: PullState::Closed,
        ..merged(1)
    };

    let fresh = Tracked {
        checked_at: unix_now(),
        ..merged(1)
    };

    assert!(due(PullCheck::App, vec![merged(1)]));
    assert!(!due(PullCheck::Off, vec![merged(1)]));
    assert!(!due(PullCheck::App, vec![fresh, closed]));
    assert!(!due(PullCheck::App, Vec::new()));
}

#[test]
fn a_failed_check_is_repeated_only_after_the_interval_or_a_new_lock() {
    let mut model = with_check(PullCheck::App, vec![merged(1)]);
    assert!(model.start_if_due());
    model.checking.reset();

    assert!(!model.start_if_due());

    model.handle(PullsMsg::Shown {
        sources: sources("nixos-unstable-small"),
        pulls: vec![merged(1)],
        set_aside: None,
    });

    assert!(model.start_if_due());
}

#[test]
fn a_reached_limit_stops_the_checks_until_it_ends() {
    let mut model = with_check(PullCheck::App, vec![merged(1)]);
    model.limited_until = unix_now() + 600;

    assert!(!model.start_if_due());

    model.limited_until = unix_now() - 1;

    assert!(model.start_if_due());
}

#[test]
fn a_second_pull_request_waits_for_the_first() {
    let mut model = PullsModel::default();
    model.add("5".to_owned(), String::new());
    assert!(model.adding());

    model.add("gitlab.com/a/b".to_owned(), String::new());
    assert_eq!(model.add_error(), "", "the second one was not looked at");

    model.cancel_add();
    assert!(model.adding(), "the first one has not ended yet");
}
