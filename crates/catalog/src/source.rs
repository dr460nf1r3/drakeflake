use core::time::Duration;
use std::path::Path;

use drakeflake_exec::Context;
use drakeflake_request::Request;

use crate::error::CatalogError;
use crate::manifest::Manifest;

pub const LIST: &str = "Components-x86_64-linux.xml.gz";
pub const ICONS: &str = "icons-64x64.tar.gz";
pub const MANIFEST: &str = "manifest.json";

const FOLDER: &str =
    "https://github.com/dr460nf1r3/drakeflake-appstream/releases/download/nixos-unstable";
const TIMEOUT: Duration = Duration::from_mins(10);
const MANIFEST_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_BYTES: usize = 64 * 1024 * 1024;
const MAX_MANIFEST_BYTES: usize = 64 * 1024;

pub fn manifest(exec: &Context) -> Result<Manifest, CatalogError> {
    let url = address(MANIFEST);

    Request::new(&url, MANIFEST_TIMEOUT, MAX_MANIFEST_BYTES)
        .follow()
        .get(exec)?
        .body
        .parse()
}

/// Refuses a file that is not the one of the manifest.
pub fn download(
    exec: &Context,
    manifest: &Manifest,
    name: &'static str,
    to: &Path,
) -> Result<(), CatalogError> {
    let url = address(name);

    Request::new(&url, TIMEOUT, MAX_BYTES)
        .follow()
        .save(exec, to)?;

    manifest.check(name, to)
}

fn address(name: &str) -> String {
    format!("{FOLDER}/{name}")
}
