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
    Encode(serde_json::Error),
    CacheWrite(io::Error),
}

impl EvaluateError {
    #[must_use = "only inspects the error"]
    pub fn is_cancelled(&self) -> bool {
        match self {
            Self::Flake(error) => error.is_cancelled(),
            Self::Fallback { build: _, eval } => eval.is_cancelled(),
            Self::Read { path: _, source: _ }
            | Self::Parse(_)
            | Self::Encode(_)
            | Self::CacheWrite(_) => false,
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
            Self::Encode(error) => write!(f, "cannot encode the persisted entries: {error}"),
            Self::CacheWrite(error) => write!(f, "cannot write the cache: {error}"),
        }
    }
}

impl core::error::Error for EvaluateError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Flake(error) => error.source(),
            Self::Read { path: _, source } => Some(source),
            Self::Fallback { build: _, eval } => eval.source(),
            Self::Encode(error) => Some(error),
            Self::CacheWrite(error) => Some(error),
            Self::Parse(error) => error.source(),
        }
    }
}

impl From<FlakeError> for EvaluateError {
    fn from(error: FlakeError) -> Self {
        Self::Flake(error)
    }
}
