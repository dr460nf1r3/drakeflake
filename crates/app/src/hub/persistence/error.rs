use core::fmt;

use drakeflake_evaluate::EvaluateError;
use drakeflake_exec::ExecError;
use drakeflake_scan::ScanError;

use super::super::HubError;

#[derive(Debug)]
pub enum PersistenceError {
    NoTarget,
    Evaluate(EvaluateError),
    Scan(ScanError),
    NoHelper,
    NoElevation,
    EmptyCommand,
    Run(ExecError),
    Refused(String),
    Unexpected(serde_json::Error),
}

impl fmt::Display for PersistenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoTarget => HubError::NoTarget.fmt(f),
            Self::Evaluate(error) => error.fmt(f),
            Self::Scan(error) => error.fmt(f),
            Self::NoHelper => {
                f.write_str("The privileged helper (drakeflake-helper) is not installed")
            }
            Self::NoElevation => {
                f.write_str("None of pkexec, run0 or the macOS administrator dialog is available")
            }
            Self::EmptyCommand => f.write_str("empty elevation command"),
            Self::Run(error) => error.fmt(f),
            Self::Refused(stderr) => write!(
                f,
                "Could not list the files with administrator rights: {stderr}"
            ),
            Self::Unexpected(error) => write!(f, "Unexpected scan result: {error}"),
        }
    }
}

impl core::error::Error for PersistenceError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Evaluate(error) => Some(error),
            Self::Scan(error) => Some(error),
            Self::Run(error) => Some(error),
            Self::Unexpected(error) => Some(error),
            Self::NoTarget
            | Self::NoHelper
            | Self::NoElevation
            | Self::EmptyCommand
            | Self::Refused(_) => None,
        }
    }
}
