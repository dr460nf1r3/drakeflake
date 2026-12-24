use core::fmt;
use std::ffi::OsString;
use std::io;
use std::process::{Child, Command, Stdio};

use super::argv::arg;
use super::find_program;

/// Starts this program with `sh -c <script>` instead of a terminal, as the self-test does with its stub.
pub const TERMINAL_ENV: &str = "DRAKEFLAKE_TERMINAL";

pub const OPENER: &str = if cfg!(target_os = "macos") {
    "open"
} else {
    "xdg-open"
};
const TERMINALS: &[(&str, &[&str])] = &[
    ("xdg-terminal-exec", &[]),
    ("konsole", &["-e"]),
    ("ghostty", &["-e"]),
    ("kitty", &[]),
    ("alacritty", &["-e"]),
    ("foot", &[]),
    ("wezterm", &["start", "--"]),
    ("kgx", &["--"]),
    ("gnome-terminal", &["--"]),
    ("xfce4-terminal", &["-x"]),
    ("xterm", &["-e"]),
];

#[derive(Debug)]
pub enum LaunchError {
    NoTerminal,
    EmptyCommand,
    Spawn { program: String, source: io::Error },
}

impl fmt::Display for LaunchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTerminal => f.write_str(
                "no terminal emulator found (install konsole or set up xdg-terminal-exec)",
            ),
            Self::EmptyCommand => f.write_str("empty command"),
            Self::Spawn { program, source } => write!(f, "{program}: {source}"),
        }
    }
}

impl core::error::Error for LaunchError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Spawn { source, program: _ } => Some(source),
            Self::NoTerminal | Self::EmptyCommand => None,
        }
    }
}

pub fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

pub fn command_line(words: &[OsString]) -> String {
    words
        .iter()
        .map(|word| quote(&word.to_string_lossy()))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn wait_after(script: &str) -> String {
    format!(
        "{script}; status=$?; echo; if [ $status -ne 0 ]; then echo \"Failed (exit $status).\"; fi; printf 'Press Enter to close.'; read -r _"
    )
}

pub fn open(script: &str) -> Result<(), LaunchError> {
    spawn_detached(&terminal_command(script, std::env::var_os(TERMINAL_ENV))?)
}

/// The argv that shows `script` in a terminal. `chosen` wins over every terminal found.
pub fn terminal_command(
    script: &str,
    chosen: Option<OsString>,
) -> Result<Vec<OsString>, LaunchError> {
    if let Some(program) = chosen.filter(|program| !program.is_empty()) {
        return Ok(vec![program, arg("sh"), arg("-c"), arg(script)]);
    }

    if cfg!(target_os = "macos") {
        log::debug!("opening Terminal.app");
        return Ok(vec![
            arg("osascript"),
            arg("-e"),
            arg(terminal_app_script(script)),
        ]);
    }

    let (program, args) = TERMINALS
        .iter()
        .find_map(|(name, args)| find_program(name).map(|path| (path, *args)))
        .ok_or(LaunchError::NoTerminal)?;

    log::debug!("opening a terminal with {}", program.display());

    let mut command = vec![arg(&program)];
    command.extend(args.iter().map(arg));
    command.extend([arg("sh"), arg("-c"), arg(script)]);

    Ok(command)
}

fn terminal_app_script(script: &str) -> String {
    // The login shell reads this line, and fish takes a backslash inside single quotes as an escape.
    let quoted = script.split('\\').map(quote).collect::<Vec<_>>();
    let line = format!("sh -c {}", quoted.join(r"\\"));
    let escaped = line.replace('\\', "\\\\").replace('"', "\\\"");
    format!("tell application \"Terminal\"\nactivate\ndo script \"{escaped}\"\nend tell")
}

pub fn spawn_detached(command: &[OsString]) -> Result<(), LaunchError> {
    use std::os::unix::process::CommandExt as _;

    let (program, args) = command.split_first().ok_or(LaunchError::EmptyCommand)?;
    let shown = program.to_string_lossy();
    log::debug!("starting detached: {shown} {args:?}");

    let child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(|source| LaunchError::Spawn {
            program: shown.clone().into_owned(),
            source,
        })?;

    if let Err(err) = reap(child, shown.clone().into_owned()) {
        log::warn!("cannot watch {shown}: {err}");
    }

    Ok(())
}

pub(super) fn reap(mut child: Child, program: String) -> io::Result<std::thread::JoinHandle<()>> {
    std::thread::Builder::new()
        .name("df-reap".to_owned())
        .spawn(move || match child.wait() {
            Ok(status) if status.success() => {}
            Ok(status) => log::warn!("{program} failed ({status})"),
            Err(err) => log::warn!("waiting for {program} failed: {err}"),
        })
}

#[cfg(test)]
mod tests;
