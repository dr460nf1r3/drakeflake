use std::path::Path;

use drakeflake_exec::Captured;
use drakeflake_exec::testing::{Call, ScriptedRunner};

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
