use core::fmt;
use std::io;
use std::path::PathBuf;

use drakeflake_flake::FlakeError;
use drakeflake_store::ParseError;

#[derive(Debug)]
pub enum EvaluateError {
    Flake(FlakeError),
    Read {
        path: PathBuf,
        source: io::Error,
    },
    Parse(ParseError),
    Fallback {
        build: Box<FlakeError>,
        eval: Box<FlakeError>,
    },
}

impl EvaluateError {
    #[must_use = "only inspects the error"]
    pub fn is_cancelled(&self) -> bool {
        match self {
            Self::Flake(error) => error.is_cancelled(),
            Self::Fallback { build: _, eval } => eval.is_cancelled(),
            Self::Read { path: _, source: _ } | Self::Parse(_) => false,
        }
    }

    /// What Nix wrote when it ran and failed.
    #[must_use = "only inspects the error"]
    pub fn output(&self) -> Option<&str> {
        match self {
            Self::Flake(error) => error.output(),
            Self::Fallback { build: _, eval } => eval.output(),
            Self::Read { path: _, source: _ } | Self::Parse(_) => None,
        }
    }
}

impl fmt::Display for EvaluateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Flake(error) => error.fmt(f),
            Self::Read { path, source } => {
                write!(f, "cannot read {}: {source}", path.display())
            }
            Self::Parse(error) => error.fmt(f),
            Self::Fallback { build, eval } => write!(f, "{build}\n{eval}"),
        }
    }
}

impl core::error::Error for EvaluateError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Flake(error) => error.source(),
            Self::Read { path: _, source } => Some(source),
            Self::Fallback { build: _, eval } => eval.source(),
            Self::Parse(error) => error.source(),
        }
    }
}

impl From<FlakeError> for EvaluateError {
    fn from(error: FlakeError) -> Self {
        Self::Flake(error)
    }
}
