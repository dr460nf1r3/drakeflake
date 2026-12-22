mod check;
mod error;
mod evaluate;
mod health;
mod icons;
mod links;
mod run;
mod single_instance;
mod state;
pub mod watch;
mod worker;

#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::io::Write as _;

pub use check::InputUpdate;
use check::{check, names};
pub use drakeflake_exec::Context;
use drakeflake_flake::Nix;
use error::CheckError;
use health::Health;
pub use icons::icon_dir;
pub use links::{InputLine, MenuLines, menu_lines, open_link, open_manager};
pub use run::run;
pub use single_instance::single_instance_or_exit;
pub use state::{CheckStatus, Request, State};

const CHECK_ONCE: &str = "--check-once";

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

/// Each tray's `main` exits with the code of a one-off check.
pub enum Start {
    Tray(Nix),
    CheckOnce(i32),
}

#[must_use = "a one-off check must end the process with its code"]
pub fn start(program: &str) -> Start {
    let mode = Mode::from_arg(std::env::args_os().nth(1).as_deref());

    // Default level first so the config load itself is logged.
    drakeflake_log::init(&mode.log_name(program), drakeflake_log::DEFAULT_LEVEL);
    let config = drakeflake_config::load().config;
    drakeflake_log::set_level(config.general.log_level);
    let nix = Nix::system();

    if mode == Mode::CheckOnce {
        let (code, line) = check_once_result(check(&nix));

        // The exit code still tells the result when stdout is closed.
        writeln!(std::io::stdout(), "{line}").ok();
        for note in Health::read(config.tray, nix.context()).notes() {
            writeln!(std::io::stdout(), "{note}").ok();
        }

        return Start::CheckOnce(code);
    }

    Start::Tray(nix)
}

fn check_once_result(result: Result<Vec<InputUpdate>, CheckError>) -> (i32, String) {
    match result {
        Ok(updates) if updates.is_empty() => (0_i32, "up to date".to_owned()),
        Ok(updates) => (0_i32, format!("updates available: {}", names(&updates))),
        Err(error) => (1_i32, format!("error: {error}")),
    }
}
