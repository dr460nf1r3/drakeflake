use std::path::Path;
use std::sync::{Arc, Mutex};

use drakeflake_exec::testing::{Call, ScriptedRunner};
use drakeflake_exec::{Captured, ExecError};

use super::*;

fn asked(step: UpkeepStep, stderr: &'static str) -> (String, BTreeMap<String, GuardAnswer>) {
    let (runner, context) = ScriptedRunner::start(move |_: &Call| {
        Ok(Captured::new(Some(1_i32), Vec::new(), stderr.to_owned()))
    });

    let nodes = ["alpha", "beta"].map(|name| name.parse().unwrap());

    let answers = Colmena::new("/stub/colmena".into()).upkeep(
        &context,
        &GuardRequest {
            flake_dir: Path::new("/flake"),
            nodes: &nodes,
            ssh_config: None,
        },
        step,
        None,
    );

    let command = runner.calls()[0]
        .args
        .last()
        .unwrap()
        .to_string_lossy()
        .into_owned();

    (command, answers)
}

#[test]
fn each_node_answers_for_itself() {
    let (command, answers) = asked(
        UpkeepStep::Collect { keep_days: 14 },
        "alpha | 12 store paths deleted, 812.40 MiB freed\nalpha | Succeeded\n beta | ssh: connect to host 192.0.2.12 port 22: Connection timed out\n beta | Failed: Child process exited with error code: 255\n",
    );

    assert!(
        command.ends_with("' 'drakeflake' 'collect' '14'"),
        "{command}"
    );
    assert_eq!(
        answers["alpha"],
        GuardAnswer::Done(vec!["12 store paths deleted, 812.40 MiB freed".to_owned()])
    );
    assert!(matches!(&answers["beta"], GuardAnswer::Refused(Some(why)) if why.starts_with("ssh:")));
}

/// The reply of a run that printed too much or took too long holds no output.
#[test]
fn a_lost_reply_keeps_the_answers_of_the_nodes_that_ended() {
    let error = ExecError::OutputTooLarge {
        program: "colmena".to_owned(),
        limit: 1000,
    };

    let lost = error.clone();
    let (_runner, context) = ScriptedRunner::start(move |call: &Call| {
        let deleted = "alpha | deleting '/nix/store/x'\n".repeat(600_000);

        call.print_stderr(&format!(
            "{deleted}alpha | 12 store paths deleted, 812.40 MiB freed\nalpha | Succeeded\n beta | deleting '/nix/store/y'\n"
        ));
        Err(lost.clone())
    });

    let output = Arc::new(Mutex::new(0_usize));
    let seen = Arc::clone(&output);
    let nodes = ["alpha", "beta"].map(|name| name.parse().unwrap());
    let answers = Colmena::new("/stub/colmena".into()).upkeep(
        &context,
        &GuardRequest {
            flake_dir: Path::new("/flake"),
            nodes: &nodes,
            ssh_config: None,
        },
        UpkeepStep::Collect { keep_days: 30 },
        Some(&LineSink::new(move |_| *seen.lock().unwrap() += 1)),
    );

    assert_eq!(
        answers["alpha"],
        GuardAnswer::Done(vec!["12 store paths deleted, 812.40 MiB freed".to_owned()])
    );
    assert_eq!(
        answers["beta"],
        GuardAnswer::Refused(Some(error.to_string()))
    );
    assert_eq!(
        *output.lock().unwrap(),
        600_003,
        "the Console shows every line"
    );
}

#[test]
fn the_freed_space_is_nixs_last_line_about_it() {
    let lines = |lines: &[&str]| -> Vec<String> { lines.iter().map(|&line| line.into()).collect() };

    assert_eq!(
        freed(&lines(&[
            "removing old generations of profile /nix/var/nix/profiles/system",
            "12 store paths deleted, 812.40 MiB freed",
            "note: a later line",
        ])),
        Some("812.40 MiB")
    );
    assert_eq!(freed(&lines(&["finding garbage collector roots..."])), None);
}

/// Runs the script with programs that only write down their arguments.
fn ran(step: &str) -> (bool, String) {
    let dir = std::env::temp_dir().join(format!("drakeflake-upkeep-{step}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let log = dir.join("ran");

    for program in ["nix-collect-garbage", "systemd-run"] {
        let path = dir.join(program);
        std::fs::write(
            &path,
            format!("#!/bin/sh\necho \"{program} $*\" >>'{}'\n", log.display()),
        )
        .unwrap();
        std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .unwrap();
    }

    let path = format!("{}:{}", dir.display(), std::env::var("PATH").unwrap());
    let done = std::process::Command::new("sh")
        .args(["-c", UPKEEP_SCRIPT, "drakeflake", step, "14"])
        .env("PATH", path)
        .status()
        .unwrap()
        .success();

    let written = std::fs::read_to_string(log).unwrap_or_default();
    std::fs::remove_dir_all(dir).unwrap();
    (done, written)
}

#[test]
fn the_script_keeps_the_asked_days() {
    assert_eq!(
        ran("collect"),
        (
            true,
            "nix-collect-garbage --delete-older-than 14d\n".to_owned()
        )
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_restart_leaves_time_for_the_answer() {
    let (done, log) = ran("restart");

    assert!(done);
    assert!(
        log.contains("--on-active=2") && log.trim_end().ends_with("systemctl reboot"),
        "{log}"
    );
}

#[test]
fn an_unknown_step_runs_nothing() {
    assert_eq!(ran("format"), (false, String::new()));
}
