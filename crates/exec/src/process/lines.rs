use core::fmt;
use std::sync::Arc;

use super::redact::redact_output;

/// Bytes kept of one line. A program that never ends its line must not fill the memory.
const MAX_LINE: usize = 64 * 1024;

/// Gets each line a background run writes to stderr while it runs, as the Console shows it.
#[derive(Clone)]
pub struct LineSink(Arc<dyn Fn(&str) + Send + Sync>);

impl LineSink {
    #[must_use = "the sink is only built, nothing is called yet"]
    pub fn new(sink: impl Fn(&str) + Send + Sync + 'static) -> Self {
        Self(Arc::new(sink))
    }

    pub fn send(&self, line: &str) {
        (self.0)(line);
    }
}

impl fmt::Debug for LineSink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LineSink")
    }
}

/// Cuts a byte stream into lines. A chunk may end inside a line or inside a UTF-8 character.
#[derive(Debug)]
pub struct Lines {
    sink: LineSink,
    pending: Vec<u8>,
}

impl Lines {
    #[must_use = "the splitter is only built, nothing is fed yet"]
    pub const fn new(sink: LineSink) -> Self {
        Self {
            sink,
            pending: Vec::new(),
        }
    }

    pub fn feed(&mut self, chunk: &[u8]) {
        for piece in chunk.split_inclusive(|byte| *byte == b'\n') {
            let text = piece.strip_suffix(b"\n").unwrap_or(piece);

            if self.pending.len().saturating_add(text.len()) > MAX_LINE {
                self.drop_overwritten();
            }

            let room = MAX_LINE.saturating_sub(self.pending.len());
            self.pending.extend(text.iter().take(room));

            if text.len() < piece.len() {
                let line = core::mem::take(&mut self.pending);
                self.send(&line);
            }
        }
    }

    /// A progress line goes back to its start for each step, and an error can come after the last.
    fn drop_overwritten(&mut self) {
        if let Some(last) = self.pending.iter().rposition(|byte| *byte == b'\r') {
            self.pending.drain(..=last);
        }
    }

    /// The last line of a program that ends without a newline.
    pub fn finish(&mut self) {
        let rest = core::mem::take(&mut self.pending);

        if !rest.is_empty() {
            self.send(&rest);
        }
    }

    fn send(&self, line: &[u8]) {
        let text = String::from_utf8_lossy(line);
        self.sink.send(&redact_output(text.trim_end_matches('\r')));
    }
}

#[cfg(test)]
mod tests;
