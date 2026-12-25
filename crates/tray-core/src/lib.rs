mod check;
mod error;
mod evaluate;
mod fleet;
mod health;
mod icons;
mod links;
mod menu;
mod pulls;
mod remote;
mod run;
mod single_instance;
mod specialisations;
mod state;
mod upgrade;
mod vulnerabilities;
pub mod watch;
mod worker;

#[cfg(test)]
mod tests;

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::Write as _;

pub use check::InputUpdate;
use check::{CheckResult, check, names};
pub use drakeflake_exec::Context;
use drakeflake_flake::Nix;
pub use drakeflake_open::open_manager;
use drakeflake_pulls::PullsError;
pub use fleet::{FlakeFleet, FleetState};
pub use health::Health;
pub use icons::icon_dir;
pub use links::open_link;
pub use menu::{Action, MenuEntry, MenuItem, menu};
pub use pulls::PullsState;
pub use remote::{Behind, Remote};
pub use run::run;
use single_instance::single_instance;
pub use specialisations::Specialisations;
pub use state::{CheckStatus, Request, State};
use upgrade::check_upgrade;
pub use upgrade::{Outdated, Upgrade};
pub use vulnerabilities::Vulnerabilities;
use vulnerabilities::check_vulnerabilities;

const CHECK_ONCE: &str = "--check-once";

/// Both trays write one log, so the troubleshooting page names one file.
const LOG_NAME: &str = "drakeflake-tray";

#[derive(Debug, PartialEq, Eq)]
struct OneOff {
    code: i32,
    lines: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Tray,
    CheckOnce,
}

impl Mode {
    fn from_arg(arg: Option<&OsStr>) -> Self {
        if arg.is_some_and(|arg| arg == CHECK_ONCE) {
            Self::CheckOnce
        } else {
            Self::Tray
        }
    }

    /// A check run next to the live tray must not rotate the tray's log file.
    fn log_name(self, program: &str) -> String {
        match self {
            Self::Tray => program.to_owned(),
            Self::CheckOnce => format!("{program}-check"),
        }
    }
}

/// The returned file holds the tray lock until the process exits.
#[must_use = "dropping the file releases the tray lock"]
pub fn tray_or_exit(bin: &str) -> (Nix, File) {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let mode = Mode::from_arg(args.first().map(OsString::as_os_str));

    if mode == Mode::CheckOnce {
        let config = open_log(mode, &args);
        let nix = Nix::system();
        let mut once = check_once_result(check(&nix, &[]));
        once.lines
            .extend(Health::read(config.tray, nix.context()).notes());
        fleet_once(&mut once, &nix, &config.fleet);
        pulls_once(&mut once, &nix, &config);
        daily_once(&mut once, &nix, &config);

        print_and_exit(&once);
    }

    // A refused second tray must not write to, or rotate, the running tray's log.
    let instance = single_instance_or_exit(bin);
    open_log(mode, &args);

    (Nix::system(), instance)
}

fn open_log(mode: Mode, args: &[OsString]) -> drakeflake_config::Config {
    // Default level first so the config load itself is logged.
    drakeflake_log::init(&mode.log_name(LOG_NAME), drakeflake_log::DEFAULT_LEVEL);
    for arg in unknown_args(args) {
        drakeflake_log::warn!("ignoring the unknown argument {}", arg.display());
    }

    let config = drakeflake_config::load().config;
    drakeflake_log::set_level(config.general.log_level);

    config
}

/// A typo of `--check-once` starts the tray, so the log names it.
fn unknown_args(args: &[OsString]) -> impl Iterator<Item = &OsString> {
    args.iter().filter(|arg| *arg != CHECK_ONCE)
}

fn check_once_result(result: CheckResult) -> OneOff {
    let (code, line) = match result {
        Ok(updates) if updates.is_empty() => (0_i32, "up to date".to_owned()),
        Ok(updates) => (0_i32, format!("updates available: {}", names(&updates))),
        Err(error) => (1_i32, format!("error: {error}")),
    };

    OneOff {
        code,
        lines: vec![line],
    }
}

/// Checks every flake with Tray checks on, as one round of the tray would.
fn fleet_once(once: &mut OneOff, nix: &Nix, settings: &drakeflake_config::Fleet) {
    if settings.tray_flakes().next().is_none() {
        return;
    }

    if drakeflake_config::fleet_busy() {
        once.lines
            .push("fleet: skipped while DrakeFlake changes nodes".to_owned());
        return;
    }

    let state = FleetState::default().after(fleet::check_round(nix, settings));
    fleet_once_lines(once, &state);
}

fn fleet_once_lines(once: &mut OneOff, state: &FleetState) {
    let (lines, failed) = state.once_lines();
    once.lines.extend(lines);

    if failed {
        once.code = 1_i32;
    }
}

/// Asks GitHub when a check is due, and leaves the notification to the tray.
fn pulls_once(once: &mut OneOff, nix: &Nix, config: &drakeflake_config::Config) {
    if config.pull_requests.check != drakeflake_config::PullCheck::AppTray {
        return;
    }

    let task = pulls::Task {
        ask: pulls::Ask::WhenDue,
        news: pulls::News::Leave,
    };

    match pulls::check_round(nix.context(), config, task) {
        Ok(round) => {
            once.lines.extend(round.state.notes());

            if let Some(failure) = round.failure {
                once.lines.push(format!("pull requests: error: {failure}"));
                once.code = 1_i32;
            }
        }
        Err(PullsError::NotLocal) => {}
        Err(error) => {
            once.lines.push(format!("pull requests: error: {error}"));
            once.code = 1_i32;
        }
    }
}

/// Prints what the last run of the slow checks found. They take too long to run here.
fn daily_once(once: &mut OneOff, nix: &Nix, config: &drakeflake_config::Config) {
    if config.tray.remote {
        let known = remote::check_remote(nix, config, pulls::Ask::Never).state;
        once.lines.extend(known.0.iter().map(Behind::note));
    }

    if config.tray.vulnerabilities {
        let known = check_vulnerabilities(nix, config, pulls::Ask::Never).state;
        once.lines.extend(known.note());
    }

    if config.tray.upgrade {
        let known = check_upgrade(nix, config, pulls::Ask::Never).state;
        once.lines.extend(known.0.iter().map(Outdated::note));
    }
}

fn print_and_exit(once: &OneOff) -> ! {
    // The exit code still tells the result when stdout is closed.
    for line in &once.lines {
        writeln!(std::io::stdout(), "{line}").ok();
    }

    #[expect(
        clippy::exit,
        reason = "a one-off check ends the process with its code"
    )]
    std::process::exit(once.code);
}

fn single_instance_or_exit(bin: &str) -> File {
    single_instance().unwrap_or_else(|refusal| {
        // The exit code still tells the refusal when stderr is closed.
        writeln!(std::io::stderr(), "{bin}: {refusal}").ok();

        #[expect(
            clippy::exit,
            reason = "a second or unguarded tray must not run, and nothing needs cleaning up"
        )]
        std::process::exit(refusal.exit_code());
    })
}
