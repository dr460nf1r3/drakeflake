use std::io;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread::JoinHandle;

use crate::socket::{SendError, send};
use crate::{
    HOME_USER_VAR, OPTION_VAR, OpenOption, OpenPackage, OpenRequest, PACKAGE_VAR, SECTION_VAR,
    SPECIALISATION_VAR, Section, TARGET_VAR,
};

const MANAGER: &str = "drakeflake";
/// Qt and the other toolkits read it when the first window opens.
const TOKEN_VAR: &str = "XDG_ACTIVATION_TOKEN";

/// The open window answers, or a new one starts. Off the caller's thread, which draws the menu or
/// answers KRunner.
pub fn open_manager(request: OpenRequest) {
    let asked = std::thread::Builder::new()
        .name("open-manager".to_owned())
        .spawn(move || match ask(&request, send) {
            Ok(()) => {}
            Err(SendError::NoWindow(error)) => {
                log::debug!("no open window took the request: {error}");
                start_manager(&request);
            }
            Err(error) => log::warn!("cannot open the manager: {error}"),
        });

    if let Err(error) = asked {
        log::warn!("cannot open the manager: {error}");
    }
}

/// A refusal comes from an open window of an older version, which at least comes to the front.
fn ask(
    request: &OpenRequest,
    send: impl Fn(&OpenRequest) -> Result<(), SendError>,
) -> Result<(), SendError> {
    let front = OpenRequest {
        target: request.target.clone(),
        token: request.token.clone(),
        ..OpenRequest::default()
    };

    let page = OpenRequest {
        section: request.section,
        ..front.clone()
    };

    let refused = |answer: &Result<(), SendError>| matches!(answer, Err(SendError::Refused));
    let mut answer = send(request);

    for older in [page, front] {
        if refused(&answer) {
            answer = send(&older);
        }
    }

    answer
}

fn start_manager(request: &OpenRequest) {
    let program = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(MANAGER)))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| PathBuf::from(MANAGER));

    log::debug!("opening the manager: {}", program.display());

    let mut command = Command::new(&program);
    command.envs(variables(request));

    if let Err(error) = spawn_detached(&mut command) {
        log::warn!("cannot start {}: {error}", program.display());
    }
}

fn variables(request: &OpenRequest) -> impl Iterator<Item = (&'static str, &str)> {
    [
        (SECTION_VAR, request.section.map(Section::as_str)),
        (TARGET_VAR, request.target.as_deref()),
        (SPECIALISATION_VAR, request.specialisation.as_deref()),
        (OPTION_VAR, request.option.as_ref().map(OpenOption::as_str)),
        (
            PACKAGE_VAR,
            request.package.as_ref().map(OpenPackage::as_str),
        ),
        (HOME_USER_VAR, request.home_user.as_deref()),
        (TOKEN_VAR, request.token.as_deref()),
    ]
    .into_iter()
    .filter_map(|(name, value)| Some((name, value?)))
}

pub fn spawn_detached(command: &mut Command) -> io::Result<()> {
    use std::os::unix::process::CommandExt as _;

    let program = command.get_program().to_string_lossy().into_owned();
    let child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()?;

    if let Err(error) = reap(child, program.clone()) {
        log::warn!("cannot watch {program}: {error}");
    }

    Ok(())
}

/// A child nobody waits for stays a zombie until this program quits.
pub fn reap(mut child: Child, program: String) -> io::Result<JoinHandle<()>> {
    std::thread::Builder::new()
        .name("df-reap".to_owned())
        .spawn(move || match child.wait() {
            Ok(status) if status.success() => {}
            Ok(status) => log::warn!("{program} failed ({status})"),
            Err(error) => log::warn!("waiting for {program} failed: {error}"),
        })
}

#[cfg(test)]
mod tests;
