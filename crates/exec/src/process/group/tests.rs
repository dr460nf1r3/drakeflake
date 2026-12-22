use std::process::Command;

use super::*;

const fn unsignalled(_child: &Child, _signal: Signal, _program: &str) {}

#[test]
fn a_child_that_ignores_sigkill_does_not_block_the_stop() {
    let child = Command::new("sleep").arg("30").spawn().unwrap();
    let pid = Pid::from_raw(i32::try_from(child.id()).unwrap()).unwrap();
    let started = Instant::now();

    stop_with(child, "sleep", unsignalled, Duration::from_millis(100));

    assert!(started.elapsed() < Duration::from_secs(5));
    rustix::process::kill_process(pid, Signal::KILL).unwrap();
}

#[test]
fn a_stopped_child_is_reaped() {
    let mut command = Command::new("sleep");
    own_group(command.arg("30"));
    let child = command.spawn().unwrap();
    let pid = Pid::from_raw(i32::try_from(child.id()).unwrap()).unwrap();

    stop(child, "sleep");

    assert!(rustix::process::test_kill_process(pid).is_err());
}

#[test]
fn a_child_reaped_elsewhere_is_not_reported_as_running() {
    let mut child = Command::new("true").spawn().unwrap();
    let pid = Pid::from_raw(i32::try_from(child.id()).unwrap()).unwrap();
    rustix::process::waitpid(Some(pid), rustix::process::WaitOptions::empty()).unwrap();

    assert!(matches!(
        exits_before(&mut child, Instant::now()),
        Exit::Unknown(_)
    ));
}
