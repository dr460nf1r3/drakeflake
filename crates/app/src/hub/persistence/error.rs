use drakeflake_exec::ExecError;
use drakeflake_scan::ScanError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PersistenceError {
    #[error("{0}")]
    Scan(#[source] ScanError),
    #[error("The privileged helper (drakeflake-helper) is not installed")]
    NoHelper,
    #[error("None of pkexec, run0 or the macOS administrator dialog is available")]
    NoElevation,
    #[error("empty elevation command")]
    EmptyCommand,
    #[error("{0}")]
    Run(#[source] ExecError),
    #[error("Could not list the files with administrator rights: {0}")]
    Refused(String),
    #[error("Unexpected scan result: {0}")]
    Unexpected(#[source] serde_json::Error),
}
