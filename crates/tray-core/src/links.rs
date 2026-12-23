use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::SystemTime;

use crate::state::State;

const MANAGER: &str = "drakeflake";
const TARGET_VAR: &str = "DRAKEFLAKE_TARGET";

/// What a tray menu shows below the summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuLines {
    pub notes: Vec<String>,
    pub inputs: Vec<InputLine>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputLine {
    pub label: String,
    pub link: Option<String>,
}

#[must_use = "this only reads the clock"]
fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |age| i64::try_from(age.as_secs()).unwrap_or(i64::MAX))
}

#[must_use = "this only builds the lines, the tray shows them"]
pub fn menu_lines(state: &State) -> MenuLines {
    let now = unix_now();
    let inputs = state
        .updates
        .iter()
        .map(|update| InputLine {
            label: update.label(now),
            link: update.link.clone(),
        })
        .collect();

    MenuLines {
        notes: state.notes(),
        inputs,
    }
}

/// Links come from `flake.lock`, which is untrusted text, so only `http(s)` ones are opened.
pub fn open_link(url: &str) {
    if !is_web_link(url) {
        drakeflake_log::warn!("not opening {url:?}: only http(s) links are opened");
        return;
    }

    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };

    spawn_detached(Command::new(opener).arg(url));
}

fn is_web_link(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

/// `target` names the saved flake to load, instead of the one used last.
pub fn open_manager(target: Option<&str>) {
    let program = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(MANAGER)))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| PathBuf::from(MANAGER));

    drakeflake_log::debug!("opening the manager: {}", program.display());

    let mut command = Command::new(&program);

    if let Some(target) = target {
        command.env(TARGET_VAR, target);
    }

    spawn_detached(&mut command);
}

/// The child is reaped in the background, or it stays a zombie until the tray quits.
fn spawn_detached(command: &mut Command) {
    use std::os::unix::process::CommandExt as _;

    let program = command.get_program().to_string_lossy().into_owned();
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn();

    match child {
        Ok(mut child) => {
            let waited = program.clone();
            let reaper = std::thread::Builder::new()
                .name("reap-child".to_owned())
                .spawn(move || {
                    if let Err(error) = child.wait() {
                        drakeflake_log::warn!("waiting for {waited} failed: {error}");
                    }
                });

            if let Err(error) = reaper {
                drakeflake_log::warn!("cannot watch {program}: {error}");
            }
        }
        Err(error) => drakeflake_log::warn!("cannot start {program}: {error}"),
    }
}

#[cfg(test)]
mod tests;
