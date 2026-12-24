use core::fmt;
use std::io;

use drakeflake_exec::ExecError;

use crate::tools::Tool;

#[derive(Debug)]
pub enum CheckupError {
    Run(ExecError),
    Tool {
        tool: Tool,
        message: String,
    },
    BadAnswer {
        tool: Tool,
        source: serde_json::Error,
    },
    Temporary(io::Error),
    /// The file changed since it was checked, or has a shape the app does not edit.
    NothingToFix(String),
    /// Never written, since the result would not parse.
    Broken(String),
}

impl CheckupError {
    #[must_use = "only inspects the error"]
    pub const fn is_cancelled(&self) -> bool {
        matches!(self, Self::Run(ExecError::Cancelled(_)))
    }
}

impl fmt::Display for CheckupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Run(error) => error.fmt(f),
            Self::Tool { tool, message } => write!(f, "{}: {message}", tool.name()),
            Self::BadAnswer { tool, source } => {
                write!(f, "cannot read the answer of {}: {source}", tool.name())
            }
            Self::Temporary(error) => write!(f, "cannot use a temporary file: {error}"),
            Self::NothingToFix(file) => write!(
                f,
                "{file} cannot be changed automatically. Check again if you edited it since."
            ),
            Self::Broken(file) => write!(f, "the fix would leave {file} with a syntax error"),
        }
    }
}

impl core::error::Error for CheckupError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Run(error) => Some(error),
            Self::BadAnswer { source, tool: _ } => Some(source),
            Self::Temporary(error) => Some(error),
            Self::Tool {
                tool: _,
                message: _,
            }
            | Self::NothingToFix(_)
            | Self::Broken(_) => None,
        }
    }
}
