use std::path::PathBuf;

use drakeflake_fs::DirsError;

pub const DEFAULT_FLAKE_PATH: &str = "/etc/nixos";
pub const DEFAULT_DARWIN_FLAKE_PATH: &str = "/etc/nix-darwin";

const FILE_NAME: &str = "config.toml";

#[must_use = "only returns the path"]
pub const fn default_flake_path() -> &'static str {
    if cfg!(target_os = "macos") {
        DEFAULT_DARWIN_FLAKE_PATH
    } else {
        DEFAULT_FLAKE_PATH
    }
}

pub fn default_flake_path_owned() -> String {
    default_flake_path().to_owned()
}

pub fn config_path() -> Result<PathBuf, DirsError> {
    Ok(drakeflake_fs::config_dir()?.join(FILE_NAME))
}
