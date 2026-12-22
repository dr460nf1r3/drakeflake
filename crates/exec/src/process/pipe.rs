use std::io::Read;
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::Instant;

use super::lines::{LineSink, Lines};

const CHUNK_BYTES: usize = 16 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Overflowed;

struct Output {
    bytes: Vec<u8>,
    limit: usize,
    overflowed: bool,
}

impl Output {
    /// Past the limit the pipe is still drained, so the child never blocks on a full pipe.
    fn push(&mut self, chunk: &[u8]) {
        if self.overflowed || self.bytes.len().saturating_add(chunk.len()) > self.limit {
            self.overflowed = true;
            self.bytes = Vec::new();
        } else {
            self.bytes.extend_from_slice(chunk);
        }
    }

    fn take(&mut self) -> Result<Vec<u8>, Overflowed> {
        if self.overflowed {
            return Err(Overflowed);
        }

        Ok(core::mem::take(&mut self.bytes))
    }
}

pub struct Collector {
    output: Arc<Mutex<Output>>,
    closed: mpsc::Receiver<()>,
    done: bool,
}

impl Collector {
    /// Never blocks past the deadline on a grandchild that keeps the pipe open.
    pub fn closed_by(&mut self, deadline: Instant) -> bool {
        if !self.done {
            let left = deadline.saturating_duration_since(Instant::now());
            self.done = self.closed.recv_timeout(left).is_ok();
        }

        self.done
    }

    pub fn take(self, program: &str, pipe: &str) -> Result<Vec<u8>, Overflowed> {
        if !self.done {
            log::warn!("{program} exited but its {pipe} was not closed, output truncated");
        }

        self.output
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }
}

/// The text with invalid bytes replaced, and the original bytes only when a replacement was needed.
pub fn decode(bytes: Vec<u8>) -> (String, Option<Vec<u8>>) {
    match String::from_utf8(bytes) {
        Ok(text) => (text, None),
        Err(err) => (
            String::from_utf8_lossy(err.as_bytes()).into_owned(),
            Some(err.into_bytes()),
        ),
    }
}

pub fn read_pipe(
    pipe: Option<impl Read + Send + 'static>,
    limit: usize,
    sink: Option<LineSink>,
) -> Collector {
    let output = Arc::new(Mutex::new(Output {
        bytes: Vec::new(),
        limit,
        overflowed: false,
    }));

    let (sender, closed) = mpsc::channel();
    let shared = Arc::clone(&output);

    std::thread::spawn(move || {
        let mut chunk = vec![0_u8; CHUNK_BYTES];
        let mut lines = sink.map(Lines::new);

        if let Some(mut pipe) = pipe {
            loop {
                match pipe.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(count) => {
                        let read = chunk.get(..count).unwrap_or_default();

                        if let Some(lines) = &mut lines {
                            lines.feed(read);
                        }

                        shared
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .push(read);
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::Interrupted => {}
                    Err(err) => {
                        log::warn!("reading command output failed: {err}");
                        break;
                    }
                }
            }
        }

        if let Some(lines) = &mut lines {
            lines.finish();
        }

        if sender.send(()).is_err() {
            log::debug!("output reader finished after the collector stopped waiting");
        }
    });

    Collector {
        output,
        closed,
        done: false,
    }
}

#[cfg(test)]
mod tests;
