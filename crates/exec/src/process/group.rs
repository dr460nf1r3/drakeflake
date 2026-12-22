use core::time::Duration;
use std::os::unix::process::CommandExt as _;
use std::process::{Child, Command};
use std::time::Instant;

use rustix::process::{Pid, Signal};

const TERM_GRACE: Duration = Duration::from_secs(2);
const KILL_GRACE: Duration = Duration::from_secs(2);
const EXIT_POLL: Duration = Duration::from_millis(10);

type Signaller = fn(&Child, Signal, &str);

#[derive(Debug)]
enum Exit {
    Exited,
    Running,
    /// `try_wait` failed, which with `WNOHANG` means the child was already reaped.
    Unknown(std::io::Error),
}

pub fn own_group(command: &mut Command) {
    command.process_group(0);
}

pub fn stop(child: Child, program: &str) {
    stop_with(child, program, signal_group, KILL_GRACE);
}

fn stop_with(mut child: Child, program: &str, signal: Signaller, kill_grace: Duration) {
    signal(&child, Signal::TERM, program);
    exits_before(&mut child, Instant::now() + TERM_GRACE);

    // Also after a clean exit: descendants may have ignored SIGTERM.
    signal(&child, Signal::KILL, program);

    match exits_before(&mut child, Instant::now() + kill_grace) {
        Exit::Exited => return,
        Exit::Unknown(err) => {
            log::warn!("cannot tell whether {program} exited: {err}");
            return;
        }
        Exit::Running => {}
    }

    // A root child (pkexec) cannot be signalled, and waiting for it would hold the operation.
    log::warn!("{program} is still running after SIGKILL, reaping it in the background");
    let owner = program.to_owned();

    std::thread::spawn(move || {
        if let Err(err) = child.wait() {
            log::warn!("reaping {owner} after stopping it failed: {err}");
        }
    });
}

fn exits_before(child: &mut Child, deadline: Instant) -> Exit {
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return Exit::Exited,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(EXIT_POLL),
            Ok(None) => return Exit::Running,
            Err(err) => return Exit::Unknown(err),
        }
    }
}

pub fn signal_group(child: &Child, signal: Signal, program: &str) {
    signal_group_of(child.id(), signal, program);
}

pub fn signal_group_of(leader: u32, signal: Signal, program: &str) {
    let Some(group) = i32::try_from(leader).ok().and_then(Pid::from_raw) else {
        log::debug!("{program} has no usable process id");
        return;
    };

    // ESRCH just means the group is already gone.
    if let Err(err) = rustix::process::kill_process_group(group, signal)
        && err != rustix::io::Errno::SRCH
    {
        log::warn!("signalling the group of {program} failed: {err}");
    }
}

/// Evaluations must not outlive the app and hold gigabytes.
/// Cleared for setuid programs (pkexec), whose writes are not interrupted.
#[cfg(target_os = "linux")]
pub fn kill_with_parent(command: &mut Command) {
    let parent = rustix::process::getpid();

    #[expect(
        unsafe_code,
        reason = "pre_exec in the child between fork and exec: only async-signal-safe calls"
    )]
    // SAFETY: prctl(PR_SET_PDEATHSIG) and getppid are async-signal-safe, and
    // the error is built from a raw errno without allocating. The closure only
    // reads a copied pid. Nothing else runs between fork and exec.
    unsafe {
        command.pre_exec(move || {
            rustix::process::set_parent_process_death_signal(Some(Signal::KILL))
                .map_err(std::io::Error::from)?;

            // A parent that died before the prctl never sends the signal.
            if rustix::process::getppid() == Some(parent) {
                Ok(())
            } else {
                Err(std::io::Error::from(rustix::io::Errno::SRCH))
            }
        });
    }
}

/// macOS has no parent death signal, so children end by timeout or cancel.
#[cfg(not(target_os = "linux"))]
pub const fn kill_with_parent(_command: &mut Command) {}

#[cfg(test)]
mod tests;
