use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::Write as _;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

use crate::format::{Style, format_record};
use crate::terminal::echo;
use crate::{PANIC_TARGET, STDERR_TARGET};

const MAX_SIZE: u64 = 5 * 1024 * 1024;
/// After a failed rotation the file grows this much before the next try.
const RETRY_BYTES: u64 = 256 * 1024;
const KEEP: u32 = 3;

/// Once open, the file stays: a failed rotation keeps writing to the old one.
pub enum FileLogger {
    File(LogFile),
    Unavailable(String),
}

pub struct LogFile {
    path: PathBuf,
    limit: u64,
    sink: Mutex<Sink>,
}

struct Sink {
    file: File,
    size: u64,
    rotate_at: u64,
}

impl Sink {
    fn is_deleted(&self) -> bool {
        self.file.metadata().is_ok_and(|meta| meta.nlink() == 0)
    }
}

impl FileLogger {
    pub fn open(path: PathBuf) -> Self {
        Self::open_with_limit(path, MAX_SIZE)
    }

    fn open_with_limit(path: PathBuf, limit: u64) -> Self {
        match open_sink(&path, limit) {
            Ok(sink) => Self::File(LogFile {
                path,
                limit,
                sink: Mutex::new(sink),
            }),
            Err(err) => Self::Unavailable(format!("cannot open {}: {err}", path.display())),
        }
    }

    pub fn failure(&self) -> Option<&str> {
        match self {
            Self::File(_) => None,
            Self::Unavailable(reason) => Some(reason),
        }
    }

    fn write_line(&self, line: &str) {
        if let Self::File(file) = self {
            file.write_line(line);
        }
    }
}

impl LogFile {
    fn write_line(&self, line: &str) {
        let mut sink = self.sink.lock().unwrap_or_else(PoisonError::into_inner);

        if sink.is_deleted()
            && let Ok(fresh) = open_sink(&self.path, self.limit)
        {
            *sink = fresh;
        }

        if sink.size >= sink.rotate_at {
            // The open file is renamed with its path, so on failure the lines keep going to it.
            match rotate(&self.path).and_then(|()| open_sink(&self.path, self.limit)) {
                Ok(fresh) => *sink = fresh,
                Err(_) => sink.rotate_at = sink.size.saturating_add(RETRY_BYTES),
            }
        }

        if sink.file.write_all(line.as_bytes()).is_ok() {
            sink.size = sink
                .size
                .saturating_add(u64::try_from(line.len()).unwrap_or(u64::MAX));
        }
    }
}

impl log::Log for FileLogger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &log::Record<'_>) {
        if !self.enabled(record.metadata()) {
            return;
        }

        let (time, message) = (SystemTime::now(), record.args().to_string());
        let (level, target) = (record.level(), record.target());

        self.write_line(&format_record(time, level, target, &message, Style::Plain));
        if echoes(target) {
            echo(time, level, target, &message);
        }
    }

    fn flush(&self) {
        if let Self::File(file) = self {
            let mut sink = file.sink.lock().unwrap_or_else(PoisonError::into_inner);

            // A logger has nowhere to report its own failures.
            sink.file.flush().ok();
        }
    }
}

fn echoes(target: &str) -> bool {
    target != STDERR_TARGET && target != PANIC_TARGET
}

/// Logs can hold paths and URLs, so only the user may read them.
fn open_sink(path: &Path, limit: u64) -> std::io::Result<Sink> {
    if let Some(dir) = path.parent() {
        DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    }

    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(path)?;

    let size = file.metadata().map_or(0, |meta| meta.len());

    Ok(Sink {
        file,
        size,
        rotate_at: limit,
    })
}

pub fn rotate(path: &Path) -> std::io::Result<()> {
    let numbered = |n: u32| {
        let mut name = path.as_os_str().to_owned();
        name.push(format!(".{n}"));
        PathBuf::from(name)
    };

    // The user moved it away, and shifting the history again would only lose its oldest file.
    if !fs::exists(path)? {
        return Ok(());
    }

    // Older files are missing until the history fills up.
    for n in (1..KEEP).rev() {
        fs::rename(numbered(n), numbered(n + 1)).ok();
    }

    fs::rename(path, numbered(1))
}

#[cfg(test)]
mod tests;
