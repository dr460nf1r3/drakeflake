//! Says while an operation waits for the password dialog of polkit, which can open behind the window.

#[cfg(all(test, target_os = "linux"))]
mod tests;

use core::time::Duration;
use std::fs;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::{self, Builder};

use super::{Mailbox, SystemMsg};

const POLL: Duration = Duration::from_millis(250);

/// Once the password is right, the program that it was asked for takes this name away.
const DIALOG: &str = "pkexec";

pub(super) fn watched<T>(system: &Mailbox<SystemMsg>, work: impl FnOnce() -> T) -> T {
    let (running, ended) = mpsc::channel::<()>();

    thread::scope(|scope| {
        let watcher =
            Builder::new()
                .name("df-password".to_owned())
                .spawn_scoped(scope, move || {
                    let mut waits = false;

                    while ended.recv_timeout(POLL) == Err(RecvTimeoutError::Timeout) {
                        let now = runs_below(std::process::id(), DIALOG);

                        if now != waits {
                            system.post(SystemMsg::AsksPassword(now));
                            waits = now;
                        }
                    }
                });

        if let Err(error) = watcher {
            log::warn!("nothing will say that a password is awaited: {error}");
        }

        let result = work();
        drop(running);
        result
    })
}

/// Only Linux has these files. On a Mac the dialog is in front of everything.
fn runs_below(pid: u32, name: &str) -> bool {
    let Ok(threads) = fs::read_dir(format!("/proc/{pid}/task")) else {
        return false;
    };

    threads
        .filter_map(Result::ok)
        .filter_map(|thread| fs::read_to_string(thread.path().join("children")).ok())
        .any(|children| {
            children
                .split_whitespace()
                .filter_map(|child| child.parse().ok())
                .any(|child| is_named(child, name) || runs_below(child, name))
        })
}

fn is_named(pid: u32, name: &str) -> bool {
    fs::read_to_string(Path::new("/proc").join(pid.to_string()).join("comm"))
        .is_ok_and(|comm| comm.trim_end() == name)
}
