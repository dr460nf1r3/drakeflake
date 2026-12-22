#[cfg(test)]
mod tests;

use std::path::{Component, PathBuf};

use drakeflake_plan::{FILE_NAME, header_line};
use log::warn;

pub const FILES_PREFIX: &str = "# drakeflake-files: ";

/// The header is plain text anyone can edit, so only names below the entry's directory are believed.
fn relative_entry(file: &str) -> Option<PathBuf> {
    let path = PathBuf::from(file);
    let below = !path.as_os_str().is_empty()
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_)));

    if below {
        Some(path)
    } else {
        warn!("ignoring file list entry \"{file}\" in {FILE_NAME}: not below the entry's folder");
        None
    }
}

/// `None` when the entry has no usable file list. An empty list is an entry without parts.
#[must_use = "the header is only parsed"]
pub fn generated_files(entry_text: &str) -> Option<Vec<PathBuf>> {
    let json = header_line(entry_text, FILES_PREFIX)?;

    match serde_json::from_str::<Vec<String>>(json) {
        Ok(files) => Some(
            files
                .into_iter()
                .filter_map(|file| relative_entry(&file))
                .collect(),
        ),
        Err(err) => {
            warn!("ignoring corrupt file list in {FILE_NAME}: {err}");
            None
        }
    }
}
