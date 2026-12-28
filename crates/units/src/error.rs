use drakeflake_exec::{Captured, ExecError};
use thiserror::Error;

/// A page has room for one line.
const MAX_REASON_CHARS: usize = 200;

#[derive(Debug, Error)]
pub enum UnitsError {
    #[error("{0}")]
    Run(#[source] ExecError),
    /// The last line of the program that failed.
    #[error("{0}")]
    Failed(String),
    #[error("The answer of systemctl is unreadable: {0}")]
    Unreadable(#[source] serde_json::Error),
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
