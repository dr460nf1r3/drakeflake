use std::path::PathBuf;

use drakeflake_flake::{Host, SystemKind};
use drakeflake_plan::ManagedState;
use drakeflake_render::{HostName, UserName};
use serde_json::json;

use super::SystemModel;
use super::runs::{LastResult, RunKind, RunState};
use super::target::TargetState;
use crate::hub::test_support::console_lines;
use crate::hub::{
    HubError, InputsMsg, LoadGeneration, Mode, Outcome, SetupMsg, SystemMsg, TargetInfo,
};
use crate::startup::Overrides;

fn posted_flakes(model: &SystemModel) -> Vec<String> {
    model
        .hub
        .mail()
        .inputs
        .take()
        .into_iter()
        .filter_map(|message| match message {
            InputsMsg::Flake(flake) => Some(flake),
            InputsMsg::Lock(_)
            | InputsMsg::Checks {
                flake: _,
                checks: _,
            }
            | InputsMsg::Updated(_)
            | InputsMsg::Preview(_)
            | InputsMsg::Guided(_) => None,
        })
        .collect()
}

fn host(name: &str) -> Host {
    Host {
        name: name.into(),
        kind: SystemKind::NixOs,
    }
}

#[test]
fn empty_settings_let_the_hub_choose() {
    let unset = TargetState::from(&Overrides::default().apply(&drakeflake_config::Nix {
        flake_path: "/etc/nixos".to_owned(),
        host: None,
        managed_path: None,
    }));

    assert_eq!((unset.host(), unset.managed_setting()), (None, None));

    let chosen = TargetState::from(&Overrides::default().apply(&drakeflake_config::Nix {
        flake_path: "/etc/nixos".to_owned(),
        host: Some("box".into()),
        managed_path: Some("/etc/nixos/out.nix".to_owned()),
    }));

    assert_eq!(
        (
            chosen.host().map(HostName::as_str),
            chosen.managed_setting()
        ),
        (Some("box"), Some("/etc/nixos/out.nix"))
    );
}

#[test]
fn restore_is_offered_only_after_a_failed_run_with_a_backup() {
    let backup = PathBuf::from("/tmp/backup.nix");
    let mut run = RunState::default();
    assert!(!run.can_restore());

    run.finished(Outcome::Failed, Some(backup.clone()), None);
    assert!(run.can_restore());

    run.finished(Outcome::Cancelled, None, None);
    assert_eq!(run.last_result(), LastResult::Cancelled);
    assert_eq!(run.last_backup(), Some(backup.as_path()));
    assert!(run.can_restore());

    run.mark_running("apply");
    assert!(!run.can_restore(), "not while another run is going");

    run.finished(Outcome::Succeeded, None, None);
    assert_eq!(run.last_result(), LastResult::Ok);
    assert!(!run.can_restore());

    run.finished(Outcome::Succeeded, Some(backup), None);
    run.finished(Outcome::Failed, None, None);
    assert!(
        !run.can_restore(),
        "the apply worked, something else failed"
    );
}

#[test]
fn home_state_follows_the_check() {
    let mut model = SystemModel::default();
    assert_eq!(model.home_state(), "unknown");

    let cases = [
        (vec![], None, ("none", "")),
        (vec!["alice".into()], None, ("available", "")),
        (
            vec![UserName::from("alice")],
            Some("eval failed"),
            ("error", "eval failed"),
        ),
    ];

    for (users, error, expected) in cases {
        model.handle(SystemMsg::HomeUsers {
            users,
            selected: Some("alice".into()),
            error: error.map(str::to_owned),
        });
        assert_eq!(
            (model.home_state().as_str(), model.home_error().as_str()),
            expected
        );
        assert_eq!(model.home_user(), "alice");
    }
}

#[test]
fn finished_runs_report_their_outcome() {
    let mut model = SystemModel::default();
    model.handle(SystemMsg::Running("cleanup"));
    assert!(model.running());
    assert_eq!(model.operation(), "cleanup");
    assert_eq!(model.last_result(), "");

    model.handle(SystemMsg::Finished {
        outcome: Outcome::Failed,
        backup: Some(PathBuf::from("/tmp/b.nix")),
        commit: None,
    });
    assert!(!model.running());
    assert_eq!(model.operation(), "");
    assert_eq!(model.last_result(), "failed");
    assert!(model.can_restore());
}

#[test]
fn the_commit_is_visible_with_the_outcome() {
    let mut model = SystemModel::default();
    model.handle(SystemMsg::Running("cleanup"));
    assert_eq!(model.last_commit(), "");

    model.handle(SystemMsg::Finished {
        outcome: Outcome::Succeeded,
        backup: None,
        commit: Some("b19350d".to_owned()),
    });
    assert_eq!(model.last_result(), "ok");
    assert_eq!(model.last_commit(), "b19350d");
}

#[test]
fn a_target_error_then_the_loaded_target() {
    let mut model = SystemModel::default();

    model.handle(SystemMsg::TargetError {
        generation: LoadGeneration::default(),
        flake: "/flakes/a".to_owned(),
        hosts: vec![host("box")],
        error: "no host".to_owned(),
    });
    assert_eq!(posted_flakes(&model), ["/flakes/a"]);
    assert_eq!(
        (model.target_error(), model.target_ready(), model.kind()),
        ("no host".to_owned(), false, String::new())
    );
    assert_eq!(model.hosts(), json!([{ "name": "box", "kind": "nixos" }]));

    model.handle(SystemMsg::Target(TargetInfo {
        generation: LoadGeneration::default(),
        flake: "/flakes/a".to_owned(),
        host: "box".into(),
        kind: SystemKind::Darwin,
        hosts: vec![host("box")],
        managed_path: Some(PathBuf::from("/flakes/a/drakeflake.nix")),
    }));
    assert_eq!(posted_flakes(&model), Vec::<String>::new());
    assert_eq!(
        (
            model.target_error(),
            model.target_ready(),
            model.kind(),
            model.managed_path()
        ),
        (
            String::new(),
            true,
            "darwin".to_owned(),
            "/flakes/a/drakeflake.nix".to_owned()
        )
    );
    assert_eq!(model.host(), "box");
}

#[test]
fn an_answer_for_a_left_target_changes_nothing() {
    let mut model = SystemModel::default();
    let left = LoadGeneration::default().next();

    model.handle(SystemMsg::Target(TargetInfo {
        generation: left,
        flake: "/flakes/left".to_owned(),
        ..TargetInfo::default()
    }));
    model.handle(SystemMsg::TargetError {
        generation: left,
        flake: "/flakes/left".to_owned(),
        hosts: Vec::new(),
        error: "no host".to_owned(),
    });

    assert_eq!(model.flake(), "");
    assert_eq!(model.target_error(), "");
}

#[test]
fn invalid_targets_are_refused_and_the_old_one_kept() {
    let cases = [
        ("", "box", "", "The flake path is empty"),
        ("/flakes/b", "bad host!", "", "Unsupported host name"),
        ("/flakes/b", "", "relative.nix", "must be absolute"),
        ("/flakes/b", "", "/nowhere/out.txt", "must be a .nix file"),
    ];

    for (flake, host_name, managed, expected) in cases {
        let mut model = SystemModel {
            target: TargetState::from(&drakeflake_config::Nix {
                flake_path: "/flakes/a".to_owned(),
                host: None,
                managed_path: None,
            }),
            ..SystemModel::default()
        };

        model.retarget(flake.to_owned(), host_name.to_owned(), managed.to_owned());

        let lines = console_lines(&model.hub);
        assert!(
            lines.iter().any(|line| line.contains(expected)),
            "{flake:?} {host_name:?} {managed:?}: {lines:?}"
        );
        assert_eq!(model.flake(), "/flakes/a");
        assert_eq!(model.managed_setting(), "");
        assert!(
            model
                .hub
                .mail()
                .setup
                .take()
                .iter()
                .all(|message| !matches!(message, SetupMsg::TargetChanged))
        );
    }
}

#[test]
fn run_slots_report_why_they_cannot_start() {
    let mut model = SystemModel::default();

    let unknown_mode = model.rebuild("explode".to_owned());
    assert!(unknown_mode.contains("\"explode\" is not available"));

    let bad_list = model.update_lock(json!("nixpkgs"));
    assert!(bad_list.starts_with("Invalid input list"), "{bad_list}");

    let bad_name = model.update_lock(json!(["not an input!"]));
    assert!(bad_name.contains("is not an input name"), "{bad_name}");

    assert!(!model.running());
    assert_eq!(console_lines(&model.hub), Vec::<String>::new());
}

#[test]
fn bad_generation_actions_go_to_the_console() {
    let mut model = SystemModel::default();

    model.generation_action(3, "explode".to_owned());
    model.generation_action(-1, "switch".to_owned());

    model.restore_backup();

    assert_eq!(
        console_lines(&model.hub),
        [
            "Unknown generation action \"explode\"",
            "Invalid generation -1"
        ]
    );
    assert!(!model.running());
}

#[test]
fn started_runs_show_as_running() {
    let mut model = SystemModel::default();
    model.run.finished(Outcome::Failed, None, None);

    assert_eq!(
        model.started(Err(HubError::invalid("busy")), RunKind::Other),
        "busy"
    );
    assert!(!model.running());

    model.run_started(Ok(()));
    assert!(model.running());
    assert_eq!(model.last_result(), "");
}

#[test]
fn a_refused_start_keeps_restore_on_offer() {
    let mut model = SystemModel::default();
    model
        .run
        .finished(Outcome::Failed, Some(PathBuf::from("/tmp/b.nix")), None);
    assert!(model.can_restore());

    assert_ne!(model.start_lock_update(&json!([])), "");
    assert_eq!(model.last_result(), "failed");
    assert!(model.can_restore());

    model.run_started(Err(HubError::Busy));
    assert!(model.can_restore());
}

#[test]
fn apply_takes_the_staged_plan_from_the_hub() {
    let model = SystemModel::default();
    let mut plan = ManagedState::default();
    plan.packages.insert("git".into());
    model.hub.set_staged_plan(plan);

    let (parsed, mode) = model.parse_apply("save", |can| can.apply).unwrap();
    assert_eq!(mode, Mode::Save);
    assert!(parsed.packages.contains("git"));

    assert!(model.parse_apply("save", |can| can.review).is_none());
    let lines = console_lines(&model.hub);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("\"save\" is not available"));
}

#[test]
fn a_negative_clean_up_is_refused() {
    let mut model = SystemModel::default();
    model.clean_up(-1, 0, false, false);

    assert!(!model.running());
    assert!(
        console_lines(&model.hub)
            .iter()
            .any(|line| line.contains("must not be negative"))
    );
}

#[test]
fn a_finished_lock_update_offers_a_rebuild_until_the_next_run() {
    let mut run = RunState::default();
    assert!(!run.lock_updated());

    run.start(RunKind::LockUpdate);
    assert!(!run.lock_updated(), "not while the update runs");

    run.finished(Outcome::Succeeded, None, None);
    assert!(run.lock_updated());

    run.start(RunKind::Other);
    run.finished(Outcome::Succeeded, None, None);
    assert!(!run.lock_updated(), "the rebuild used the update");

    run.start(RunKind::LockUpdate);
    run.finished(Outcome::Failed, None, None);
    assert!(!run.lock_updated(), "a failed update offers nothing");
}
