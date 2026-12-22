use super::*;
use crate::testing::{path, status};

const RUNNING: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test";
const BOOT: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";
const FLAKE: &str = "/home/user/hive";

fn record(goal: RollbackGoal) -> RollbackRecord {
    RollbackRecord {
        running: path(RUNNING),
        boot_default: path(BOOT),
        goal,
        recorded_at: 1_797_000_000,
        written_by: WrittenBy::LastDeploy,
    }
}

fn alpha() -> NodeName {
    "alpha".parse().unwrap()
}

#[test]
fn switch_and_test_go_back_to_the_running_system_and_boot_to_the_boot_default() {
    assert_eq!(record(RollbackGoal::Switch).target().as_str(), RUNNING);
    assert_eq!(record(RollbackGoal::Test).target().as_str(), RUNNING);
    assert_eq!(record(RollbackGoal::Boot).target().as_str(), BOOT);
}

#[test]
fn only_goals_that_change_a_node_get_a_record() {
    assert_eq!(
        RollbackGoal::try_from(Goal::Switch),
        Ok(RollbackGoal::Switch)
    );
    assert_eq!(RollbackGoal::try_from(Goal::Boot), Ok(RollbackGoal::Boot));
    assert_eq!(RollbackGoal::try_from(Goal::Test), Ok(RollbackGoal::Test));

    for goal in [Goal::Build, Goal::Push, Goal::DryActivate] {
        assert_eq!(RollbackGoal::try_from(goal), Err(goal));
    }
}

#[test]
fn a_record_needs_both_systems_from_the_status() {
    let mut status = NodeStatus {
        profile: Some(path(BOOT)),
        ..status(RUNNING, "running", &[])
    };

    assert_eq!(
        RollbackRecord::from_status(&status, RollbackGoal::Switch, 1_797_000_000),
        Some(record(RollbackGoal::Switch))
    );

    status.profile = None;
    assert_eq!(
        RollbackRecord::from_status(&status, RollbackGoal::Switch, 1),
        None
    );
}

#[test]
fn records_round_trip_through_the_file() {
    let mut records = RollbackRecords::default();
    records.insert(FLAKE, &alpha(), record(RollbackGoal::Boot));

    let text = records.to_json().unwrap();
    let read = RollbackRecords::from_json(&text).unwrap();

    assert_eq!(read, records);
    assert_eq!(read.get(FLAKE, "alpha"), Some(&record(RollbackGoal::Boot)));
    assert_eq!(read.get("/other", "alpha"), None);
}

#[test]
fn a_new_deploy_replaces_the_record_and_a_removal_clears_the_flake() {
    let mut records = RollbackRecords::default();
    records.insert(FLAKE, &alpha(), record(RollbackGoal::Boot));
    records.insert(FLAKE, &alpha(), record(RollbackGoal::Test));

    assert_eq!(records.of_flake(FLAKE).len(), 1);
    assert_eq!(
        records.get(FLAKE, "alpha").unwrap().goal,
        RollbackGoal::Test
    );

    assert_eq!(
        records.remove(FLAKE, "alpha"),
        Some(record(RollbackGoal::Test))
    );
    assert_eq!(records, RollbackRecords::default());
    assert_eq!(records.remove(FLAKE, "alpha"), None);
}

#[test]
fn a_record_that_fails_a_check_is_dropped_and_the_others_stay() {
    let text = format!(
        r#"{{"{FLAKE}": {{
            "alpha": {{"running": "{RUNNING}", "boot_default": "{BOOT}", "goal": "switch", "recorded_at": 1}},
            "beta": {{"running": "/nix/store/../../etc", "boot_default": "{BOOT}", "goal": "switch", "recorded_at": 1}},
            "gamma": {{"running": "{RUNNING}", "boot_default": "{BOOT}", "goal": "reboot", "recorded_at": 1}},
            "a,b": {{"running": "{RUNNING}", "boot_default": "{BOOT}", "goal": "switch", "recorded_at": 1}},
            "delta": {{"running": "{RUNNING}", "boot_default": "{BOOT}", "goal": "switch", "recorded_at": 1, "command": "rm"}}
        }}}}"#
    );

    let read = RollbackRecords::from_json(&text).unwrap();

    assert_eq!(read.of_flake(FLAKE).keys().collect::<Vec<_>>(), ["alpha"]);
}

#[test]
fn an_unreadable_file_is_an_error() {
    RollbackRecords::from_json("not json").unwrap_err();
}

#[test]
fn the_argv_sends_the_script_as_one_quoted_word_with_its_arguments() {
    let args = rollback_args(&alpha(), &record(RollbackGoal::Switch));
    let command = args.last().unwrap();

    assert_eq!(
        args[..7],
        [
            "--color",
            "never",
            "exec",
            "--verbose",
            "--on",
            "alpha",
            "--"
        ]
    );
    assert_eq!(args.len(), 8);
    assert!(command.starts_with("'sh' '-c' '"), "{command}");
    assert!(
        command.ends_with(&format!("' 'drakeflake' '{RUNNING}' 'switch'")),
        "{command}"
    );
}

#[test]
fn a_boot_record_sends_the_boot_default() {
    let args = rollback_args(&alpha(), &record(RollbackGoal::Boot));

    assert!(args.last().unwrap().ends_with(&format!("'{BOOT}' 'boot'")));
}

/// The script must reach `sh -c` unchanged, so a POSIX shell that splits the command line gives
/// back exactly the script and its arguments.
#[test]
fn the_remote_shell_gets_the_script_and_its_arguments_unsplit() {
    let args = rollback_args(&alpha(), &record(RollbackGoal::Test));
    let probe = format!(
        "set -- {}\nprintf '%s\\n' \"$#\" \"$3\" \"$4\" \"$5\" \"$6\"",
        args.last().unwrap()
    );

    let output = std::process::Command::new("sh")
        .args(["-c", &probe])
        .output()
        .unwrap();

    let text = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<&str> = text.lines().collect();

    assert_eq!(lines.first(), Some(&"6"));
    assert!(text.contains(ROLLBACK_SCRIPT.trim_end()));
    assert_eq!(lines[lines.len() - 3..], ["drakeflake", RUNNING, "test"]);
}

#[test]
fn the_script_refuses_a_system_that_is_not_there_without_touching_anything() {
    let output = std::process::Command::new("sh")
        .args([
            "-c",
            ROLLBACK_SCRIPT,
            "drakeflake",
            "/nix/store/00000000000000000000000000000000-gone",
            "switch",
        ])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(3_i32));
    assert!(String::from_utf8_lossy(&output.stdout).contains("is no longer on this node"));
}

/// 3 and 255 have their own meaning, so an activation that ends with them must not pass them on.
#[test]
fn the_script_keeps_its_own_exit_codes_for_itself() {
    use std::os::unix::fs::PermissionsExt as _;

    let root = std::env::temp_dir().join(format!("drakeflake-rollback-{}", std::process::id()));
    let bin = root.join("bin");
    let program = bin.join("switch-to-configuration");
    std::fs::create_dir_all(&bin).unwrap();

    for (exits, expected) in [(0_u8, 0_i32), (3, 1_i32), (4, 4_i32), (255, 1_i32)] {
        std::fs::write(&program, format!("#!/bin/sh\nexit {exits}\n")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();

        let system = format!("/nix/store/../..{}", root.display());
        let output = std::process::Command::new("sh")
            .args(["-c", ROLLBACK_SCRIPT, "drakeflake", &system, "test"])
            .output()
            .unwrap();

        assert_eq!(output.status.code(), Some(expected), "{exits}");
    }

    std::fs::remove_dir_all(&root).ok();
}

#[test]
fn the_script_refuses_an_unknown_goal_or_a_path_outside_the_store() {
    for (system, goal) in [(RUNNING, "dry-activate"), ("/tmp", "switch")] {
        let output = std::process::Command::new("sh")
            .args(["-c", ROLLBACK_SCRIPT, "drakeflake", system, goal])
            .output()
            .unwrap();

        assert_eq!(output.status.code(), Some(2_i32), "{system} {goal}");
    }
}

#[test]
fn the_end_of_a_run_is_read_from_the_node_lines() {
    let gone = "alpha | DrakeFlake: /nix/store/x is no longer on this node\nalpha | Failed: Child process exited with error code: 3\nERROR -----";
    let offline = "alpha | ssh: connect to host 192.0.2.11 port 22: Connection timed out\nalpha | Failed: Child process exited with error code: 255";
    let failed = "alpha | activating the configuration...\nalpha | warning: the unit nginx.service failed\nalpha | Failed: Child process exited with error code: 4";

    assert_eq!(
        rollback_end("alpha", gone.lines(), false),
        RollbackEnd::SystemGone
    );
    assert_eq!(
        rollback_end("alpha", offline.lines(), false),
        RollbackEnd::Unreachable
    );
    assert_eq!(
        rollback_end("alpha", failed.lines(), false),
        RollbackEnd::Failed(Some("warning: the unit nginx.service failed".to_owned()))
    );
    assert_eq!(
        rollback_end("alpha", gone.lines(), true),
        RollbackEnd::Succeeded
    );
    assert_eq!(
        rollback_end("beta", gone.lines(), false),
        RollbackEnd::Failed(None)
    );
}
