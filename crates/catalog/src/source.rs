use core::time::Duration;
use std::ffi::OsStr;
use std::path::Path;

use drakeflake_exec::{Context, Invocation};

use crate::error::CatalogError;

pub const LIST: &str = "Components-x86_64-linux.xml.gz";
pub const ICONS: &str = "icons-64x64.tar.gz";

const FOLDER: &str = "https://raw.githubusercontent.com/snowfallorg/nixos-appstream-data/main/appstream/nixos-unstable";
const TIMEOUT: Duration = Duration::from_secs(600);
const MAX_BYTES: &str = "67108864";
/// Written after everything else, on standard output.
const TRAILER: &str = "%{http_code} %header{etag}";

/// Returns the version tag of the file.
pub fn download(exec: &Context, name: &str, to: &Path) -> Result<String, CatalogError> {
    request(exec, name, &[OsStr::new("-o"), to.as_os_str()])
}

/// Asks for the version tag alone.
pub fn tag(exec: &Context, name: &str) -> Result<String, CatalogError> {
    request(exec, name, &["-I", "-o", "/dev/null"].map(OsStr::new))
}

fn request(exec: &Context, name: &str, output: &[&OsStr]) -> Result<String, CatalogError> {
    let url = format!("{FOLDER}/{name}");

    // First, so a ~/.curlrc cannot add a proxy login or follow redirects.
    let fixed = [
        "-q",
        "-sS",
        "--proto",
        "=https",
        "--max-filesize",
        MAX_BYTES,
        "-A",
        "DrakeFlake",
        "-w",
        TRAILER,
    ];

    let args = fixed
        .into_iter()
        .map(OsStr::new)
        .chain(output.iter().copied())
        .chain([OsStr::new("--"), OsStr::new(&url)]);

    let captured = exec.run(Invocation::new("curl", args, TIMEOUT).failure(log::Level::Debug))?;

    if !captured.success() {
        let line = captured.stderr().trim().lines().next_back();

        return Err(CatalogError::Unreachable(
            line.unwrap_or("no details").to_owned(),
        ));
    }

    // Without an ETag nothing follows the space.
    match captured.stdout().trim_start().split_once(' ') {
        Some(("200", tag)) => Ok(tag.trim_end().to_owned()),
        Some((code, _)) => Err(CatalogError::Status(code.to_owned())),
        None => Err(CatalogError::Status(captured.stdout().trim().to_owned())),
    }
}
