use core::time::Duration;
use std::ffi::OsString;
use std::fs::File;
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::Instant;

use super::LaunchError;
use crate::hub::console::Console;

const WATCHED: Duration = Duration::from_secs(5);
const POLL: Duration = Duration::from_millis(100);
const SHOWN_LINES: usize = 20;

/// Starts a program that outlives the app, and reports one that fails in its first seconds.
///
/// It writes to the file `output`, since a pipe would break when the app quits.
pub fn spawn_watched(
    console: &Console,
    command: &[OsString],
    output: &Path,
) -> Result<(), LaunchError> {
    let (program, args) = command.split_first().ok_or(LaunchError::EmptyCommand)?;
    let program = program.to_string_lossy().into_owned();
    log::debug!("starting watched: {program} {args:?}");

    let failed = |source| LaunchError::Spawn {
        program: program.clone(),
        source,
    };

    let file = File::create(output).map_err(failed)?;
    let mut child = Command::new(&program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(file.try_clone().map_err(failed)?)
        .stderr(file)
        .process_group(0)
        .spawn()
        .map_err(failed)?;

    match early_exit(&mut child).map_err(failed)? {
        None => {
            if let Err(error) = drakeflake_open::reap(child, program.clone()) {
                log::warn!("cannot watch {program}: {error}");
            }

            Ok(())
        }
        Some(status) if status.success() => Ok(()),
        Some(status) => {
            show_end(console, output);
            Err(LaunchError::Stopped { status })
        }
    }
}

fn early_exit(child: &mut Child) -> std::io::Result<Option<ExitStatus>> {
    let end = Instant::now() + WATCHED;

    while Instant::now() < end {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }

        std::thread::sleep(POLL);
    }

    Ok(None)
}

fn show_end(console: &Console, output: &Path) {
    let text = match std::fs::read(output) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(error) => {
            log::warn!("cannot read {}: {error}", output.display());
            return;
        }
    };

    let lines: Vec<&str> = text.lines().collect();

    for line in lines.iter().skip(lines.len().saturating_sub(SHOWN_LINES)) {
        console.output(line);
    }
}
