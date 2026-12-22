mod file;
mod format;
mod terminal;

#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::OnceLock;

use drakeflake_fs::DirsError;
use file::FileLogger;
use log::LevelFilter;
pub use log::{debug, error, info, trace, warn};
pub use terminal::set_terminal;

pub const DEFAULT_LEVEL: LevelFilter = LevelFilter::Info;

/// Records read back from the app's stderr tee already reached the terminal, so only the file gets them.
pub const STDERR_TARGET: &str = "stderr";

/// The default panic hook prints the same text to stderr, so the panic hook's record goes to the file only.
pub const PANIC_TARGET: &str = "panic";

static LOGGER: OnceLock<FileLogger> = OnceLock::new();

pub fn log_dir() -> Result<PathBuf, DirsError> {
    drakeflake_fs::state_dir()
}

pub fn log_file(program: &str) -> Result<PathBuf, DirsError> {
    Ok(log_dir()?.join(format!("{program}.log")))
}

pub fn init(program: &str, level: LevelFilter) {
    let path = log_file(program);
    let logger = LOGGER.get_or_init(|| match path {
        Ok(path) => FileLogger::open(path),
        Err(err) => FileLogger::Unavailable(err.to_string()),
    });

    // A second init keeps the first logger, which may write to another file.
    if let Err(err) = log::set_logger(logger) {
        warn!("logging was already set up, the log file stays as it was: {err}");
        return;
    }

    set_level(level);
    info!(
        "{program} {} started (log level {})",
        env!("CARGO_PKG_VERSION"),
        self::level()
    );

    if let Some(reason) = logger.failure() {
        warn!("no log file: {reason}. Logging to the terminal only");
    }
}

pub fn set_level(level: LevelFilter) {
    log::set_max_level(level);
}

#[must_use = "this only reads the current level"]
pub fn level() -> LevelFilter {
    log::max_level()
}
