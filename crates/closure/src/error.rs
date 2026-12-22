use core::fmt;

use drakeflake_exec::ExecError;

#[derive(Debug)]
pub enum ClosureError {
    /// Neither a running system nor a profile of this user exists.
    NoSystem,
    Run(ExecError),
    /// The last line `nix` printed.
    Nix(String),
    BadAnswer(serde_json::Error),
}

impl fmt::Display for ClosureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSystem => f.write_str("This machine runs no NixOS or nix-darwin system."),
            Self::Run(error) => error.fmt(f),
            Self::Nix(message) => f.write_str(message),
            Self::BadAnswer(error) => write!(f, "Nix gave an unexpected answer: {error}"),
        }
    }
}

impl core::error::Error for ClosureError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Run(error) => Some(error),
            Self::BadAnswer(error) => Some(error),
            Self::NoSystem | Self::Nix(_) => None,
        }
    }
}
