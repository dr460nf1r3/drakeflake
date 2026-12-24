use std::path::PathBuf;
use std::process::{Command, Stdio};

use drakeflake_open::{OpenRequest, SECTION_VAR, SPECIALISATION_VAR, Section, TARGET_VAR};

const MANAGER: &str = "drakeflake";
/// Qt and the other toolkits read it when the first window opens.
const TOKEN_VAR: &str = "XDG_ACTIVATION_TOKEN";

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

/// The open window answers, or a new one starts. Off the caller's thread, which draws the menu.
pub fn open_manager(request: OpenRequest) {
    let asked = std::thread::Builder::new()
        .name("open-manager".to_owned())
        .spawn(move || {
            if let Err(error) = drakeflake_open::send(&request) {
                drakeflake_log::debug!("no open window took the request: {error}");
                start_manager(&request);
            }
        });

    if let Err(error) = asked {
        drakeflake_log::warn!("cannot open the manager: {error}");
    }
}

fn start_manager(request: &OpenRequest) {
    let program = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(MANAGER)))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| PathBuf::from(MANAGER));

    drakeflake_log::debug!("opening the manager: {}", program.display());

    let mut command = Command::new(&program);
    command.envs(variables(request));
    spawn_detached(&mut command);
}

fn variables(request: &OpenRequest) -> impl Iterator<Item = (&'static str, &str)> {
    [
        (SECTION_VAR, request.section.map(Section::as_str)),
        (TARGET_VAR, request.target.as_deref()),
        (SPECIALISATION_VAR, request.specialisation.as_deref()),
        (TOKEN_VAR, request.token.as_deref()),
    ]
    .into_iter()
    .filter_map(|(name, value)| Some((name, value?)))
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
