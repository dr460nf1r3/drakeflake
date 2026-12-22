//! The generated files only assign values, so the option index key leaves them out.

use std::path::{Path, PathBuf};

use drakeflake_config::LayoutMode;
use drakeflake_file::FileError;

#[must_use = "the paths are only named, nothing is read"]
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

    let dir = entry.parent().map_or_else(PathBuf::new, Path::to_path_buf);
    let folder = drakeflake_file::settings_folder(&entry)
        .map_or_else(|| dir.clone(), |folder| dir.join(folder));

    vec![entry, folder]
}
