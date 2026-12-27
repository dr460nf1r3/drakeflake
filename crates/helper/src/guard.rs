//! Activates a system and goes back to the previous one unless somebody answers.

use core::time::Duration;
use std::ffi::OsStr;
use std::io::Write as _;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Instant;

use drakeflake_plan::exit;
use drakeflake_plan::guard::{QUESTION, WAIT, WAITING};

use crate::activate::{checked_system, set_profile};
use crate::error::HelperError;
use crate::exec::{resolve, run};
use crate::note;

const RUNNING: &str = "/run/current-system";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Keep,
    GoBack,
    TimedOut,
    /// The app or the session is gone.
    NobodyThere,
}

impl Verdict {
    const fn reason(self) -> &'static str {
        match self {
            Self::Keep => "Keeping the new system.",
            Self::GoBack => "Going back to the previous system…",
            Self::TimedOut => "No answer. Going back to the previous system…",
            Self::NobodyThere => "The app is gone. Going back to the previous system…",
        }
    }
}

/// Starts [`guard`] in a unit of its own, because the session of the caller may not survive the new system.
pub fn start(system: &Path) -> Result<(), HelperError> {
    let system = checked_system(system)?;
    let previous = checked_system(Path::new(RUNNING))?;
    let helper = std::env::current_exe().map_err(HelperError::OwnPath)?;

    let guarded = run(
        "systemd-run",
        [
            OsStr::new("--collect"),
            OsStr::new("--no-ask-password"),
            OsStr::new("--pipe"),
            OsStr::new("--quiet"),
            OsStr::new("--wait"),
            OsStr::new("--service-type=exec"),
            OsStr::new("--unit=drakeflake-guard"),
            OsStr::new("-E"),
            OsStr::new("LOCALE_ARCHIVE"),
            OsStr::new("-E"),
            OsStr::new("NIXOS_INSTALL_BOOTLOADER"),
            helper.as_os_str(),
            OsStr::new("guard"),
            system.as_os_str(),
            previous.as_os_str(),
        ],
    );

    guarded.map_err(as_went_back)
}

/// systemd-run ends with the code of the unit.
fn as_went_back(error: HelperError) -> HelperError {
    if let HelperError::Failed { program: _, status } = &error
        && status.code() == Some(i32::from(exit::WENT_BACK))
    {
        return HelperError::WentBack;
    }

    error
}

pub fn guard(system: &Path, previous: &Path) -> Result<(), HelperError> {
    let system = checked_system(system)?;
    let previous = checked_system(previous)?;
    let switch = system.join("bin/switch-to-configuration");

    if !came_up(run(&switch, ["test"]), &system, Path::new(RUNNING)) {
        say("The new system was not activated. Going back to the previous system…\n");
        let back = go_back(&previous);

        return Err(if matches!(back, HelperError::WentBack) {
            HelperError::NotActivated
        } else {
            back
        });
    }

    say(&format!("{WAITING}\n"));
    say(&format!("{QUESTION} ({} seconds) [y/N] ", WAIT.as_secs()));

    let verdict = ask(core::iter::from_fn(typed_line), WAIT);

    say(&format!("\n{}\n", verdict.reason()));

    if verdict == Verdict::Keep {
        set_profile(&system)?;
        return run(&switch, ["boot"]);
    }

    Err(go_back(&previous))
}

/// A failed unit fails the switch too, and that alone is no reason to go back.
fn came_up(switched: Result<(), HelperError>, system: &Path, running: &Path) -> bool {
    let Err(error) = switched else {
        return true;
    };

    note(&error.to_string());
    resolve(running).is_ok_and(|now| now == system)
}

fn go_back(previous: &Path) -> HelperError {
    // Into the journal, because writing to a terminal that is gone would stop the switch half way.
    let switched = run(
        "systemd-run",
        [
            OsStr::new("--collect"),
            OsStr::new("--no-ask-password"),
            OsStr::new("--quiet"),
            OsStr::new("--wait"),
            OsStr::new("--service-type=exec"),
            OsStr::new("--unit=drakeflake-go-back"),
            previous.join("bin/switch-to-configuration").as_os_str(),
            OsStr::new("test"),
        ],
    );

    way_back(switched, previous, Path::new(RUNNING))
}

fn way_back(switched: Result<(), HelperError>, previous: &Path, running: &Path) -> HelperError {
    match switched {
        Err(error) if !resolve(running).is_ok_and(|now| now == previous) => error,
        Err(error) => {
            note(&error.to_string());
            HelperError::WentBack
        }
        Ok(()) => HelperError::WentBack,
    }
}

fn ask(lines: impl Iterator<Item = String> + Send + 'static, wait: Duration) -> Verdict {
    let deadline = Instant::now() + wait;
    let (sender, answers) = mpsc::channel();

    std::thread::spawn(move || {
        for line in lines {
            if sender.send(line).is_err() {
                return;
            }
        }
    });

    loop {
        let left = deadline.saturating_duration_since(Instant::now());

        match answers.recv_timeout(left).as_deref().map(str::trim) {
            Ok("y") => return Verdict::Keep,
            Ok("n") => return Verdict::GoBack,
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => return Verdict::TimedOut,
            Err(RecvTimeoutError::Disconnected) => return Verdict::NobodyThere,
        }
    }
}

/// Nothing at the end of the input, which is also what a closed terminal gives.
fn typed_line() -> Option<String> {
    let mut line = String::new();
    let length = std::io::stdin().read_line(&mut line).ok()?;

    (length > 0).then_some(line)
}

fn say(text: &str) {
    let mut out = std::io::stdout();

    // The terminal may be gone, and the way back must not depend on it.
    out.write_all(text.as_bytes())
        .and_then(|()| out.flush())
        .ok();
}

#[cfg(test)]
mod tests;
