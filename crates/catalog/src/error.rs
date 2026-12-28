use std::io;
use std::path::PathBuf;

use drakeflake_request::RequestError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("There is no folder for the list of apps.")]
    NoFolder,
    #[error("{}", request_text(.0))]
    Request(#[from] RequestError),
    /// The manifest is not readable.
    #[error("The manifest of the list of apps cannot be read: {0}")]
    Manifest(#[source] serde_json::Error),
    /// The number of a manifest format this version does not know.
    #[error("The list of apps has the format {0}, which this version of DrakeFlake cannot read.")]
    Format(u64),
    /// The file with this name is not the one of the manifest.
    #[error(
        "The downloaded file {0} does not match the manifest of the list of apps. A new list may just be published, so try again later."
    )]
    Mismatch(&'static str),
    #[error("Cannot use {0}: {1}")]
    Files(PathBuf, #[source] io::Error),
    #[error("The icons cannot be unpacked: {0}")]
    Archive(#[source] io::Error),
    #[error("The list of apps cannot be read: {0}")]
    Xml(#[from] quick_xml::Error),
    /// The list ends in the middle of an app.
    #[error("The list of apps is incomplete.")]
    CutOff,
    #[error("The list of apps is empty.")]
    NoApps,
    #[error("The list of apps cannot be stored: {0}")]
    Json(#[source] serde_json::Error),
}

fn request_text(error: &RequestError) -> String {
    match error {
        RequestError::Run(cause) => cause.to_string(),
        RequestError::Failed(_) | RequestError::TooLarge(_) => {
            format!("GitHub did not send the list of apps: {error}")
        }
    }
}
