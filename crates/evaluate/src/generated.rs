//! The generated files only assign values, so the option index key leaves them out.

use std::path::PathBuf;

use drakeflake_config::LayoutMode;
use drakeflake_file::FileError;

#[must_use = "the paths are only read from the entry"]
pub fn generated_paths(
    flake: &str,
    managed_setting: Option<&str>,
    mode: LayoutMode,
) -> Vec<PathBuf> {
    let local = drakeflake_flake::local_flake_dir(flake);

    let entry = match drakeflake_file::resolve_managed_path(local.as_deref(), managed_setting, mode)
    {
        Ok(entry) => entry,
        // A remote flake has no generated files.
        Err(FileError::NoLocalFlake) => return Vec::new(),
        Err(error) => {
            log::warn!(
                "cannot locate the generated files, so a save rebuilds the option index: {error}"
            );
            return Vec::new();
        }
    };

    // Hand-written files may lie beside the parts, so the folder itself is never left out.
    let parts = std::fs::read_to_string(&entry)
        .ok()
        .and_then(|text| drakeflake_file::listed_parts(&entry, &text))
        .unwrap_or_default();

    core::iter::once(entry).chain(parts).collect()
}
