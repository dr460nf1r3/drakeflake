use std::io;
use std::path::PathBuf;

use drakeflake_exec::ExecError;
use drakeflake_fs::DirsError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum VulnixError {
    #[error("This machine runs no NixOS or nix-darwin system.")]
    NoSystem,
    #[error("{0}")]
    Run(#[source] ExecError),
    /// The last line vulnix printed.
    #[error("vulnix failed: {0}")]
    Vulnix(String),
    #[error("vulnix gave an unexpected answer: {0}")]
    BadAnswer(#[source] serde_json::Error),
    #[error("{0}")]
    NoFolder(#[source] DirsError),
    #[error("Cannot use {0}: {1}")]
    File(PathBuf, #[source] io::Error),
    #[error("Cannot read {0}: {1}")]
    BadFile(PathBuf, #[source] serde_json::Error),
}
