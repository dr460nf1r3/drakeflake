use core::fmt;

use drakeflake_file::FileError;

use super::super::HubError;

#[derive(Debug)]
pub enum RenderError {
    File(HubError),
    Values(Vec<FileError>),
}

impl RenderError {
    pub fn messages(&self) -> Vec<String> {
        match self {
            Self::File(error) => vec![error.to_string()],
            Self::Values(errors) => errors.iter().map(ToString::to_string).collect(),
        }
    }
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.messages().join("\n"))
    }
}

impl core::error::Error for RenderError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::File(error) => Some(error),
            Self::Values(_) => None,
        }
    }
}
