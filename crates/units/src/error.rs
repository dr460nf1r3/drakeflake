use core::fmt;

use drakeflake_exec::{Captured, ExecError};

/// A page has room for one line.
const MAX_REASON_CHARS: usize = 200;

#[derive(Debug)]
pub enum UnitsError {
    Run(ExecError),
    /// The last line of the program that failed.
    Failed(String),
    Unreadable(serde_json::Error),
}

impl UnitsError {
    pub(crate) fn of(captured: &Captured) -> Self {
        let last = captured
            .stderr()
            .lines()
            .rev()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("systemd gave no reason.");

        Self::Failed(last.chars().take(MAX_REASON_CHARS).collect())
    }
}

impl fmt::Display for UnitsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Run(error) => error.fmt(f),
            Self::Failed(reason) => f.write_str(reason),
            Self::Unreadable(error) => write!(f, "The answer of systemctl is unreadable: {error}"),
        }
    }
}

impl core::error::Error for UnitsError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Run(error) => Some(error),
            Self::Unreadable(error) => Some(error),
            Self::Failed(_) => None,
        }
    }
}
