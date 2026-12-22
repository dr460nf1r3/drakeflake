use core::fmt;
use std::io;
use std::path::PathBuf;

use drakeflake_exec::ExecError;
use drakeflake_fs::DirsError;

#[derive(Debug)]
pub enum VulnixError {
    NoSystem,
    Run(ExecError),
    /// The last line vulnix printed.
    Vulnix(String),
    BadAnswer(serde_json::Error),
    NoFolder(DirsError),
    File(PathBuf, io::Error),
    BadFile(PathBuf, serde_json::Error),
}

impl fmt::Display for VulnixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSystem => f.write_str("This machine runs no NixOS or nix-darwin system."),
            Self::Run(error) => error.fmt(f),
            Self::Vulnix(message) => write!(f, "vulnix failed: {message}"),
            Self::BadAnswer(error) => write!(f, "vulnix gave an unexpected answer: {error}"),
            Self::NoFolder(error) => error.fmt(f),
            Self::File(path, error) => write!(f, "Cannot use {}: {error}", path.display()),
            Self::BadFile(path, error) => write!(f, "Cannot read {}: {error}", path.display()),
        }
    }
}

impl core::error::Error for VulnixError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Run(error) => Some(error),
            Self::BadAnswer(error) | Self::BadFile(_, error) => Some(error),
            Self::NoFolder(error) => Some(error),
            Self::File(_, error) => Some(error),
            Self::NoSystem | Self::Vulnix(_) => None,
        }
    }
}
