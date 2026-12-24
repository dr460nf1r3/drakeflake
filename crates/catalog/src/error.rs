use core::fmt;
use std::io;
use std::path::PathBuf;

use drakeflake_exec::ExecError;

#[derive(Debug)]
pub enum CatalogError {
    NoFolder,
    Run(ExecError),
    /// Holds the last line `curl` printed.
    Unreachable(String),
    Status(String),
    Files(PathBuf, io::Error),
    Archive(io::Error),
    Xml(quick_xml::Error),
    /// The list ends in the middle of an app.
    CutOff,
    NoApps,
    Json(serde_json::Error),
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFolder => f.write_str("There is no folder for the list of apps."),
            Self::Run(error) => error.fmt(f),
            Self::Unreachable(line) => write!(f, "GitHub cannot be reached: {line}"),
            Self::Status(code) => write!(f, "GitHub answered with the error {code}."),
            Self::Files(path, error) => write!(f, "Cannot use {}: {error}", path.display()),
            Self::Archive(error) => write!(f, "The icons cannot be unpacked: {error}"),
            Self::Xml(error) => write!(f, "The list of apps cannot be read: {error}"),
            Self::CutOff => f.write_str("The list of apps is incomplete."),
            Self::NoApps => f.write_str("The list of apps is empty."),
            Self::Json(error) => write!(f, "The list of apps cannot be stored: {error}"),
        }
    }
}

impl core::error::Error for CatalogError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Run(error) => Some(error),
            Self::Files(_, error) | Self::Archive(error) => Some(error),
            Self::Xml(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::NoFolder
            | Self::Unreachable(_)
            | Self::Status(_)
            | Self::CutOff
            | Self::NoApps => None,
        }
    }
}

impl From<ExecError> for CatalogError {
    fn from(error: ExecError) -> Self {
        Self::Run(error)
    }
}

impl From<quick_xml::Error> for CatalogError {
    fn from(error: quick_xml::Error) -> Self {
        Self::Xml(error)
    }
}
