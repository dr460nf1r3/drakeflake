//! One JSON message per connection, ended by the sender, and a short answer once the window has it.

use core::fmt;
use core::time::Duration;
use std::fs::{File, OpenOptions, Permissions, TryLockError};
use std::io::{self, ErrorKind, Read as _, Write as _};
use std::net::Shutdown;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::thread;

use crate::OpenRequest;

const SOCKET: &str = "drakeflake-window.sock";
const LOCK: &str = "drakeflake-window.lock";
const ANSWER: &[u8] = b"ok";
const MAX_BYTES: u64 = 4096;
const PATIENCE: Duration = Duration::from_secs(2);
const OWNER_ONLY: u32 = 0o600;

/// Dropping it removes the socket, so the next request starts a new window.
#[derive(Debug)]
pub struct Listener {
    socket: PathBuf,
    _lock: File,
}

impl Drop for Listener {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_file(&self.socket) {
            log::warn!("cannot remove {}: {error}", self.socket.display());
        }
    }
}

#[derive(Debug)]
pub enum SendError {
    NoWindow(io::Error),
    /// A window of an older version does not know every page and field.
    Refused,
    Broken(io::Error),
}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoWindow(error) => write!(f, "no window is open: {error}"),
            Self::Refused => f.write_str("the window refused the request"),
            Self::Broken(error) => write!(f, "the window did not answer: {error}"),
        }
    }
}

impl core::error::Error for SendError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NoWindow(error) | Self::Broken(error) => Some(error),
            Self::Refused => None,
        }
    }
}

/// `None` while another window listens.
pub fn listen(handle: impl Fn(OpenRequest) + Send + 'static) -> io::Result<Option<Listener>> {
    listen_in(&runtime_dir()?, PATIENCE, handle)
}

pub fn send(request: &OpenRequest) -> Result<(), SendError> {
    send_in(&runtime_dir().map_err(SendError::NoWindow)?, request)
}

fn runtime_dir() -> io::Result<PathBuf> {
    drakeflake_fs::runtime_dir().map_err(io::Error::other)
}

fn listen_in(
    dir: &Path,
    patience: Duration,
    handle: impl Fn(OpenRequest) + Send + 'static,
) -> io::Result<Option<Listener>> {
    std::fs::create_dir_all(dir)?;

    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(LOCK))?;

    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Error(error)) => return Err(error),
    }

    let socket = dir.join(SOCKET);

    // The lock is ours, so a socket that is still there belongs to a window that crashed.
    match std::fs::remove_file(&socket) {
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
        Ok(()) | Err(_) => {}
    }

    let requests = UnixListener::bind(&socket)?;
    let listener = Listener {
        socket,
        _lock: lock,
    };

    std::fs::set_permissions(&listener.socket, Permissions::from_mode(OWNER_ONLY))?;

    thread::Builder::new()
        .name("open-requests".to_owned())
        .spawn(move || {
            for stream in requests.incoming() {
                serve(stream, patience, &handle);
            }
        })?;

    Ok(Some(listener))
}

fn serve(stream: io::Result<UnixStream>, patience: Duration, handle: &impl Fn(OpenRequest)) {
    match stream {
        Ok(stream) => {
            if let Err(error) = answer(&stream, patience, handle) {
                log::warn!("a request to this window is ignored: {error}");
            }
        }
        // Too many open files, for example. Without the wait the same error returns at once.
        Err(error) => {
            log::warn!("a request to this window was not read: {error}");
            thread::sleep(patience);
        }
    }
}

fn answer(
    mut stream: &UnixStream,
    patience: Duration,
    handle: &impl Fn(OpenRequest),
) -> io::Result<()> {
    stream.set_read_timeout(Some(patience))?;
    stream.set_write_timeout(Some(patience))?;

    let mut text = String::new();
    let read = stream.take(MAX_BYTES + 1).read_to_string(&mut text)?;

    if u64::try_from(read).is_ok_and(|read| read > MAX_BYTES) {
        return Err(io::Error::new(ErrorKind::InvalidData, "it is too long"));
    }

    handle(serde_json::from_str(&text)?);
    stream.write_all(ANSWER)
}

pub fn send_in(dir: &Path, request: &OpenRequest) -> Result<(), SendError> {
    let stream = UnixStream::connect(dir.join(SOCKET)).map_err(SendError::NoWindow)?;
    let answer = exchange(stream, request).map_err(SendError::Broken)?;

    if answer == ANSWER {
        Ok(())
    } else {
        Err(SendError::Refused)
    }
}

fn exchange(mut stream: UnixStream, request: &OpenRequest) -> io::Result<Vec<u8>> {
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE))?;

    stream.write_all(&serde_json::to_vec(request)?)?;
    stream.shutdown(Shutdown::Write)?;

    let mut answer = Vec::new();
    stream.take(MAX_BYTES).read_to_end(&mut answer)?;
    Ok(answer)
}

#[cfg(test)]
mod tests;
