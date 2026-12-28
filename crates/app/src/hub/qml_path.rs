#[cfg(test)]
mod tests;

use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use drakeflake_render::percent_encode;
use serde::Serializer;

pub(super) fn lossy<S>(path: &Path, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&path.to_string_lossy())
}

/// QML reads an unknown text as an empty string, not as `null`.
#[expect(clippy::ref_option, reason = "serde hands the field over by reference")]
pub(super) fn or_empty<S>(text: &Option<String>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(text.as_deref().unwrap_or_default())
}

/// QML reads an unknown time as 0, which it shows as unknown.
#[expect(clippy::ref_option, reason = "serde hands the field over by reference")]
pub(super) fn or_zero<S>(seconds: &Option<u64>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_u64(seconds.unwrap_or_default())
}

/// Percent-encoded, so `#`, `%`, `?` or spaces in a folder name cannot change which file Qt loads.
#[must_use = "only builds the URL"]
pub fn file_url(path: &Path) -> String {
    let encoded = percent_encode(path.as_os_str().as_bytes(), b"/-._~");
    format!("file://{encoded}")
}
