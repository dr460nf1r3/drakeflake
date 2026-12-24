use core::sync::atomic::{AtomicBool, Ordering};
use core::time::Duration;
use std::fs::File;
use std::io::Read as _;
use std::sync::{Arc, mpsc};

use rustix::event::{PollFd, PollFlags, Timespec};
use rustix::io::Errno;

#[cfg(test)]
mod tests;

const READ_BUFFER: usize = 8192;

/// The read thread must see the stop flag while a grandchild still holds the terminal.
const READ_IDLE: Timespec = Timespec {
    tv_sec: 0,
    tv_nsec: 100_000_000,
};

/// Only when `poll` itself fails, so the loop never spins.
const POLL_FAILED_PAUSE: Duration = Duration::from_millis(100);

/// The emulator decodes UTF-8 split across chunks itself.
/// The sender is dropped once the terminal closes or the stop flag is set.
pub(super) fn read_output(mut master: File, sender: mpsc::SyncSender<Vec<u8>>) -> Arc<AtomicBool> {
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = Arc::clone(&stop);

    if let Err(err) = rustix::fs::fcntl_setfl(&master, rustix::fs::OFlags::NONBLOCK) {
        log::warn!("cannot poll the terminal, the reader may outlive the program: {err}");
    }

    let spawned = std::thread::Builder::new()
        .name("df-pty".to_owned())
        .spawn(move || {
            let mut buffer = [0_u8; READ_BUFFER];

            while !stopped.load(Ordering::Relaxed) {
                let read = match master.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(read) => read,
                    Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                        wait_readable(&master);
                        continue;
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(err) => {
                        log::trace!("terminal closed: {err}");
                        break;
                    }
                };

                log::trace!("read {read} bytes from the terminal");

                if sender
                    .send(buffer.get(..read).unwrap_or_default().to_vec())
                    .is_err()
                {
                    return;
                }
            }
        });

    if let Err(err) = spawned {
        log::warn!("cannot read the program's output: {err}");
    }

    stop
}

fn wait_readable(master: &File) {
    let mut fds = [PollFd::new(master, PollFlags::IN)];

    match rustix::event::poll(&mut fds, Some(&READ_IDLE)) {
        Ok(_) | Err(Errno::INTR) => {}
        Err(err) => {
            log::trace!("cannot wait for the terminal: {err}");
            std::thread::sleep(POLL_FAILED_PAUSE);
        }
    }
}
