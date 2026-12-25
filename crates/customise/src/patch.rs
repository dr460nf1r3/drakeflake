use core::time::Duration;
use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use drakeflake_exec::{CURL_ARGS, Context, ExecError, Invocation};
use drakeflake_plan::{Patch, PatchName};

use crate::error::PatchError;

pub const MAX_PATCH_BYTES: usize = 256 * 1024;

const TIMEOUT: Duration = Duration::from_secs(60);
const MAX_NAME: usize = 80;

pub fn read_patch(path: &Path) -> Result<Patch, PatchError> {
    let failed = |error| PatchError::Read(path.to_owned(), error);
    let limit = u64::try_from(MAX_PATCH_BYTES).unwrap_or(u64::MAX);
    let mut bytes = Vec::new();

    File::open(path)
        .and_then(|file| file.take(limit.saturating_add(1)).read_to_end(&mut bytes))
        .map_err(failed)?;

    if bytes.len() > MAX_PATCH_BYTES {
        return Err(PatchError::TooLarge);
    }

    let name = path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());

    patch(
        &name,
        String::from_utf8(bytes).ok().ok_or(PatchError::NotText)?,
    )
}

/// The text is stored, so nothing is downloaded again later.
pub fn download_patch(exec: &Context, url: &str) -> Result<Patch, PatchError> {
    let url = url.trim();

    if !url.starts_with("https://")
        || url.contains(|ch: char| ch.is_whitespace() || ch.is_control())
    {
        return Err(PatchError::Address);
    }

    let args = CURL_ARGS.into_iter().chain([
        "--fail",
        "--globoff",
        "--location",
        "--max-redirs",
        "5",
        "--",
        url,
    ]);

    let invocation = Invocation::new("curl", args, TIMEOUT)
        .failure(log::Level::Debug)
        .max_output(MAX_PATCH_BYTES);

    let captured = exec.run(invocation).map_err(|error| {
        if matches!(
            error,
            ExecError::OutputTooLarge {
                program: _,
                limit: _
            }
        ) {
            PatchError::TooLarge
        } else {
            PatchError::Run(error)
        }
    })?;

    if !captured.success() {
        let line = captured.stderr().trim().lines().next_back();
        return Err(PatchError::Download(
            line.unwrap_or("no details").to_owned(),
        ));
    }

    if captured.raw_stdout().is_some() {
        return Err(PatchError::NotText);
    }

    let path = url.split(['?', '#']).next().unwrap_or(url);
    let name = path.rsplit('/').next().unwrap_or(path);
    patch(name, captured.into_stdout())
}

fn patch(name: &str, text: String) -> Result<Patch, PatchError> {
    // Nix has no string with a NUL character.
    if text.contains('\0') {
        return Err(PatchError::NotText);
    }

    if !text.lines().any(|line| line.starts_with("+++ ")) {
        return Err(PatchError::NotAPatch);
    }

    Ok(Patch {
        name: patch_name(name).ok_or(PatchError::NotAPatch)?,
        text,
    })
}

fn patch_name(name: &str) -> Option<PatchName> {
    let stem = [".patch", ".diff"]
        .iter()
        .find_map(|end| name.strip_suffix(end))
        .unwrap_or(name);

    let safe: String = stem
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-') {
                ch
            } else {
                '-'
            }
        })
        .take(MAX_NAME)
        .collect();

    let safe = safe.trim_start_matches(['.', '-']);
    let safe = if safe.is_empty() { "change" } else { safe };
    format!("{safe}.patch").parse().ok()
}

#[cfg(test)]
mod tests;
