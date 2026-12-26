use core::fmt;
use std::io;
use std::path::PathBuf;

use drakeflake_request::RequestError;

#[derive(Debug)]
pub enum CatalogError {
    NoFolder,
    Request(RequestError),
    /// The manifest is not readable.
    Manifest(serde_json::Error),
    /// The number of a manifest format this version does not know.
    Format(u64),
    /// The file with this name is not the one of the manifest.
    Mismatch(&'static str),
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
            Self::Request(RequestError::Run(error)) => error.fmt(f),
            Self::Request(error) => write!(f, "GitHub did not send the list of apps: {error}"),
            Self::Manifest(error) => {
                write!(
                    f,
                    "The manifest of the list of apps cannot be read: {error}"
                )
            }
            Self::Format(number) => write!(
                f,
                "The list of apps has the format {number}, which this version of DrakeFlake cannot read."
            ),
            Self::Mismatch(name) => write!(
                f,
                "The downloaded file {name} does not match the manifest of the list of apps. A new list may just be published, so try again later."
            ),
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
            Self::Request(error) => Some(error),
            Self::Files(_, error) | Self::Archive(error) => Some(error),
            Self::Xml(error) => Some(error),
            Self::Manifest(error) | Self::Json(error) => Some(error),
            Self::NoFolder | Self::Format(_) | Self::Mismatch(_) | Self::CutOff | Self::NoApps => {
                None
            }
        }
    }
}

impl From<RequestError> for CatalogError {
    fn from(error: RequestError) -> Self {
        Self::Request(error)
    }
}

impl From<quick_xml::Error> for CatalogError {
    fn from(error: quick_xml::Error) -> Self {
        Self::Xml(error)
    }
}
