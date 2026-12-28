use drakeflake_file::FileError;
use thiserror::Error;

use super::super::HubError;

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("{0}")]
    File(#[source] HubError),
    #[error("{}", texts(.0).join("\n"))]
    Values(Vec<FileError>),
}

impl RenderError {
    pub fn messages(&self) -> Vec<String> {
        match self {
            Self::File(error) => vec![error.to_string()],
            Self::Values(errors) => texts(errors),
        }
    }
}

fn texts(errors: &[FileError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}
