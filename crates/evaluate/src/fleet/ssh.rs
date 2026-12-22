use core::time::Duration;
use std::path::PathBuf;

use drakeflake_fleet::{SSH_CONFIG_ENV, ssh_config, usable_config_path};

/// Writes `name` in the runtime dir for colmena's ssh. Without the file a status check still
/// runs, only without `ConnectTimeout`, and the kill after the timeout still ends it.
pub fn write_ssh_config(name: &str, timeout: Duration) -> Option<PathBuf> {
    let path = drakeflake_fs::runtime_dir()
        .inspect_err(|error| log::warn!("no runtime dir for the fleet ssh config: {error}"))
        .ok()?
        .join(name);

    if !usable_config_path(&path) {
        log::warn!(
            "not passing {} to colmena: its path contains spaces",
            path.display()
        );
        return None;
    }

    let user_config = std::env::var_os(SSH_CONFIG_ENV).map(PathBuf::from);
    let text = ssh_config(timeout, user_config.as_deref());

    drakeflake_fs::atomic_write(&path, &text)
        .inspect_err(|error| log::warn!("cannot write {}: {error}", path.display()))
        .ok()?;

    Some(path)
}
