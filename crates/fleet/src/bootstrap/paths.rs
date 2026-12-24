//! Paths the user picks for a bootstrap. They become argv items, so each is checked to be one
//! absolute path that cannot read as a flag.

use std::path::{Component, Path};

use super::BootstrapRefusal;

/// Whether `path` lies below `flake_dir`, judged by its words alone: an absolute path without
/// `.` or `..` that starts with the folder. The caller resolves links first.
#[must_use = "only compares the paths"]
pub fn inside_flake(flake_dir: &Path, path: &Path) -> bool {
    let plain = path
        .components()
        .all(|part| matches!(part, Component::RootDir | Component::Normal(_)));

    plain && path.is_absolute() && path != flake_dir && path.starts_with(flake_dir)
}

pub(super) fn local_path(path: &str, option: &'static str) -> Result<String, BootstrapRefusal> {
    if Path::new(path).is_absolute() && !path.chars().any(char::is_control) {
        Ok(path.to_owned())
    } else {
        Err(BootstrapRefusal::LocalPath(option))
    }
}

pub(super) fn remote_path(path: &str) -> Result<String, BootstrapRefusal> {
    // nixos-anywhere puts the path into a shell command of the new machine without quotes.
    let plain = path
        .chars()
        .all(|ch| ch.is_alphanumeric() || "/._-+=@%".contains(ch));

    if path.starts_with('/') && path.len() > 1 && plain {
        Ok(path.to_owned())
    } else {
        Err(BootstrapRefusal::RemotePath)
    }
}

#[cfg(test)]
mod tests;
