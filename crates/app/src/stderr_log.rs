use std::fs::File;
use std::io::{BufRead, BufReader, Read as _, Write as _};
use std::os::fd::{AsFd as _, OwnedFd};

use log::Level;

const MARK: char = '\u{1}';

/// Output without newlines is logged in pieces of this size instead of piling up.
const MAX_LINE: usize = 64 * 1024;

/// Gives stderr back to the terminal when the copy ends, also by a panic.
struct Restore(File);

impl Drop for Restore {
    fn drop(&mut self) {
        if let Err(error) = rustix::stdio::dup2_stderr(&self.0) {
            log::warn!("cannot give stderr back to the terminal: {error}");
        }
    }
}

#[must_use = "the pattern only takes effect once set in the environment"]
pub fn qt_message_pattern() -> String {
    format!("{MARK}%{{type}}{MARK}%{{if-category}}%{{category}}: %{{endif}}%{{message}}")
}

pub fn capture() {
    let original = match std::io::stderr().as_fd().try_clone_to_owned() {
        Ok(original) => original,
        Err(error) => {
            log::warn!("stderr not captured: cannot duplicate it: {error}");
            return;
        }
    };

    let (reader, writer) = match private_pipe() {
        Ok(pipe) => pipe,
        Err(error) => {
            log::warn!("stderr not captured: no pipe: {error}");
            return;
        }
    };

    // Echoing to the redirected stderr would feed log records back into this pipe forever.
    match original.try_clone() {
        Ok(terminal) => drakeflake_log::set_terminal(File::from(terminal)),
        Err(error) => {
            log::warn!("stderr not captured: cannot duplicate it for the log echo: {error}");
            return;
        }
    }

    if let Err(error) = rustix::stdio::dup2_stderr(&writer) {
        log::warn!("stderr not captured: cannot redirect it: {error}");
        return;
    }

    drop(writer);

    let spawned = std::thread::Builder::new()
        .name("df-stderr".to_owned())
        .spawn(move || copy_lines(reader, original));

    if let Err(error) = spawned {
        // Nobody would drain the pipe: writers would block once it is full.
        log::warn!("stderr not captured: no copying thread ({error}). Discarding it");
        restore_unowned();
    }
}

/// The programs the app starts must not hold the reading end. `pipe_with` does not exist on macOS.
fn private_pipe() -> std::io::Result<(OwnedFd, OwnedFd)> {
    let (reader, writer) = rustix::pipe::pipe()?;
    rustix::io::fcntl_setfd(&reader, rustix::io::FdFlags::CLOEXEC)?;

    Ok((reader, writer))
}

/// A pipe nobody reads would block writers, so stderr goes to /dev/null instead.
fn restore_unowned() {
    let restored = File::options()
        .write(true)
        .open("/dev/null")
        .and_then(|null| rustix::stdio::dup2_stderr(&null).map_err(std::io::Error::from));

    if let Err(error) = restored {
        log::warn!("stderr is a pipe nobody reads ({error}). Writes to it may block");
    }
}

fn copy_lines(reader: OwnedFd, original: OwnedFd) {
    let mut terminal = Restore(File::from(original));

    let mut input = BufReader::new(File::from(reader));
    let mut bytes = Vec::new();

    loop {
        bytes.clear();
        match read_line(&mut input, &mut bytes) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                log::warn!("stderr copy stopped: {error}");
                break;
            }
        }

        let line = String::from_utf8_lossy(&bytes);
        let (level, text) = line_level(&line);

        if is_known_noise(text) {
            log::debug!(target: drakeflake_log::STDERR_TARGET, "{text}");
            continue;
        }

        writeln!(terminal.0, "{text}").ok();
        log::log!(target: drakeflake_log::STDERR_TARGET, level, "{text}");
    }
}

fn read_line(input: &mut impl BufRead, bytes: &mut Vec<u8>) -> std::io::Result<usize> {
    input
        .by_ref()
        .take(u64::try_from(MAX_LINE).unwrap_or(u64::MAX))
        .read_until(b'\n', bytes)
}

fn line_level(line: &str) -> (Level, &str) {
    let (tagged, text) = split_tag(line.trim_end_matches(['\n', '\r']));

    (tagged.unwrap_or(Level::Info), text)
}

/// Harmless warnings from Kirigami 6.30 (relative URLs) and Plasma's theme plugin (unknown settings-change types).
fn is_known_noise(text: &str) -> bool {
    text == "qmlRegisterType requires absolute URLs."
        || text.starts_with("Unknown type of change in KGlobalSettings::slotNotifyChange:")
}

fn split_tag(line: &str) -> (Option<Level>, &str) {
    let Some(rest) = line.strip_prefix(MARK) else {
        return (None, line);
    };

    let Some((kind, text)) = rest.split_once(MARK) else {
        return (None, line);
    };

    let level = match kind {
        "debug" => Level::Debug,
        "info" => Level::Info,
        "warning" => Level::Warn,
        _ => Level::Error,
    };

    (Some(level), text)
}

#[cfg(test)]
mod tests;
