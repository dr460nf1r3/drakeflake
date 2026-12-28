use std::io;

use drakeflake_exec::ExecError;
use thiserror::Error;

use crate::tools::Tool;

#[derive(Debug, Error)]
pub enum CheckupError {
    #[error("{0}")]
    Run(#[source] ExecError),
    #[error("{}: {message}", .tool.name())]
    Tool { tool: Tool, message: String },
    #[error("cannot read the answer of {}: {source}", .tool.name())]
    BadAnswer {
        tool: Tool,
        source: serde_json::Error,
    },
    #[error("cannot use a temporary file: {0}")]
    Temporary(#[source] io::Error),
    /// The file changed since it was checked, or has a shape the app does not edit.
    #[error("{0} cannot be changed automatically. Check again if you edited it since.")]
    NothingToFix(String),
    /// Never written, since the result would not parse.
    #[error("the fix would leave {0} with a syntax error")]
    Broken(String),
}

impl CheckupError {
    #[must_use = "only inspects the error"]
    pub const fn is_cancelled(&self) -> bool {
        matches!(self, Self::Run(ExecError::Cancelled(_)))
    }
}
