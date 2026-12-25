use std::env::{home_dir, split_paths, var_os};
use std::ffi::OsString;
use std::path::PathBuf;

const PLUGIN: &str = "krunner/dbusplugins/org.dr460nf1r3.drakeflake.krunner.desktop";

/// Looks where `KRunner` looks for its plugins.
pub fn is_installed() -> bool {
    data_folders(var_os("XDG_DATA_HOME"), home_dir(), var_os("XDG_DATA_DIRS"))
        .into_iter()
        .any(|folder| folder.join(PLUGIN).is_file())
}

/// An empty variable counts as unset, and relative folders are ignored, as the XDG specification says.
fn data_folders(
    own: Option<OsString>,
    home: Option<PathBuf>,
    shared: Option<OsString>,
) -> Vec<PathBuf> {
    let own = own
        .map(PathBuf::from)
        .filter(|folder| folder.is_absolute())
        .or_else(|| Some(home?.join(".local/share")));

    let shared = shared
        .filter(|folders| !folders.is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".into());

    own.into_iter()
        .chain(split_paths(&shared))
        .filter(|folder| folder.is_absolute())
        .collect()
}

#[cfg(test)]
mod tests;
