use core::time::Duration;
use std::path::Path;

use drakeflake_exec::Context;
use drakeflake_request::{Answer, Detail, Request, RequestError};

use crate::error::CatalogError;

pub const LIST: &str = "Components-x86_64-linux.xml.gz";
pub const ICONS: &str = "icons-64x64.tar.gz";

const FOLDER: &str = "https://raw.githubusercontent.com/snowfallorg/nixos-appstream-data/main/appstream/nixos-unstable";
const TIMEOUT: Duration = Duration::from_mins(10);
const MAX_BYTES: usize = 64 * 1024 * 1024;

/// Returns the version tag of the file.
pub fn download(exec: &Context, name: &str, to: &Path) -> Result<String, CatalogError> {
    request(name, |request| request.save(exec, to))
}

/// Asks for the version tag alone.
pub fn tag(exec: &Context, name: &str) -> Result<String, CatalogError> {
    request(name, |request| request.head(exec))
}

fn request(
    name: &str,
    send: impl FnOnce(Request<'_>) -> Result<Answer, RequestError>,
) -> Result<String, CatalogError> {
    let url = format!("{FOLDER}/{name}");
    let request = Request::new(&url, TIMEOUT, MAX_BYTES).details(&[Detail::Header("etag")]);
    let answer = send(request)?;

    match answer.status {
        200 => Ok(answer.details.concat()),
        code => Err(CatalogError::Status(code)),
    }
}
