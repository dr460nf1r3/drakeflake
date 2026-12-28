use core::time::Duration;
use std::path::PathBuf;

use drakeflake_plan::exit;

use super::{HelperError, Verdict, as_went_back, ask, came_up, way_back};

const LONG: Duration = Duration::from_secs(30);

#[test]
fn only_a_yes_keeps_the_system() {
    for (typed, verdict) in [
        ("y\n", Verdict::Keep),
        ("n\n", Verdict::GoBack),
        ("\nyes please\ny\n", Verdict::Keep),
        ("", Verdict::NobodyThere),
        ("what\n", Verdict::NobodyThere),
    ] {
        assert_eq!(
            ask(typed.lines().map(str::to_owned), LONG),
            verdict,
            "{typed:?}"
        );
    }
}

#[test]
fn silence_ends_with_the_time() {
    let nobody_types = core::iter::from_fn(|| {
        std::thread::sleep(LONG);
        None
    });

    let verdict = ask(nobody_types, Duration::from_millis(20));

    assert_eq!(verdict, Verdict::TimedOut);
}

fn unit_failed() -> Result<(), HelperError> {
    Err(HelperError::Spawn {
        program: "switch-to-configuration".to_owned(),
        source: std::io::Error::other("a unit failed"),
    })
}

/// Two systems, and for each one a link that names it as the running system.
fn systems() -> (tempfile::TempDir, [PathBuf; 2], [PathBuf; 2]) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let systems = ["new", "previous"].map(|name| root.join(name));
    let running = ["runs-new", "runs-previous"].map(|name| root.join(name));

    for (system, link) in systems.iter().zip(&running) {
        std::fs::create_dir_all(system).unwrap();
        std::os::unix::fs::symlink(system, link).unwrap();
    }

    (dir, systems, running)
}

#[test]
fn only_a_system_that_runs_can_be_kept() {
    let (_dir, [new, _], [runs_new, runs_previous]) = systems();

    assert!(came_up(Ok(()), &new, &runs_new));
    assert!(came_up(unit_failed(), &new, &runs_new));
    assert!(!came_up(unit_failed(), &new, &runs_previous));
}

#[test]
fn a_failed_unit_does_not_hide_that_the_previous_system_runs() {
    let (_dir, [_, previous], [runs_new, runs_previous]) = systems();

    assert!(matches!(
        way_back(unit_failed(), &previous, &runs_previous),
        HelperError::WentBack
    ));
    assert!(matches!(
        way_back(unit_failed(), &previous, &runs_new),
        HelperError::Spawn {
            program: _,
            source: _
        }
    ));
}

#[test]
fn only_the_code_of_the_way_back_says_that_the_user_did_not_keep_it() {
    let ended = |code: &str| {
        crate::exec::run("/bin/sh", ["-c", &format!("exit {code}")])
            .map_err(as_went_back)
            .unwrap_err()
            .exit_code()
    };

    assert_eq!(ended("6"), exit::WENT_BACK);
    assert_eq!(ended("5"), exit::TOOL);
}
