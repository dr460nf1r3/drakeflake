use core::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_config::{Config, ConfigError};

use crate::hub::{Hub, TargetsChanged};
use crate::startup::Overrides;

#[derive(Default)]
pub enum SaveTo {
    #[default]
    UserConfig,
    #[cfg_attr(not(test), expect(dead_code, reason = "only tests save elsewhere"))]
    File(PathBuf),
}

impl SaveTo {
    fn save(&self, config: &Config) -> Result<(), ConfigError> {
        match self {
            Self::UserConfig => config.save(),
            Self::File(path) => drakeflake_config::save_to(config, path),
        }
    }
}

/// The settings file as saved. Environment overrides never reach it.
#[derive(Default)]
pub struct SavedConfig {
    config: RefCell<Config>,
    overrides: Overrides,
    save_to: SaveTo,
    hub: Arc<Hub>,
}

impl SavedConfig {
    pub fn new(hub: Arc<Hub>, config: Config, overrides: Overrides, save_to: SaveTo) -> Self {
        hub.set_saved_targets(&config.targets);

        Self {
            config: RefCell::new(config),
            overrides,
            save_to,
            hub,
        }
    }

    pub fn read<T>(&self, part: impl FnOnce(&Config) -> T) -> T {
        part(&self.config.borrow())
    }

    pub const fn overrides(&self) -> &Overrides {
        &self.overrides
    }

    pub fn update(&self, edit: impl FnOnce(&mut Config)) {
        let target_changed = {
            let mut config = self.config.borrow_mut();
            let before = config.targets.clone();
            edit(&mut config);

            match self.save_to.save(&config) {
                Ok(()) => log::debug!("settings saved"),
                Err(err) => self.hub.log_error(save_failure(&err)),
            }

            if before != config.targets {
                self.hub.set_saved_targets(&config.targets);
                self.hub.mail().targets.post(TargetsChanged);
            }

            before.active().nix != config.targets.active().nix
        };

        if !target_changed {
            return;
        }

        if self.overrides.flake.is_some() || self.overrides.host.is_some() {
            self.hub.log(
                "Note: DRAKEFLAKE_FLAKE or DRAKEFLAKE_HOST is set and overrides the saved target on the next start.",
            );
        }

        if self.overrides.managed.is_some() {
            self.hub.log("Note: DRAKEFLAKE_MANAGED_FILE is set and overrides the saved output path on the next start.");
        }
    }
}

/// The library error says what is wrong. What the user can do about it belongs here.
fn save_failure(err: &ConfigError) -> String {
    match err {
        ConfigError::UnreadableExisting { path: _, source: _ }
        | ConfigError::UnparsableExisting { path: _, source: _ } => {
            format!("Cannot save settings: {err}. Fix or remove the file.")
        }
        ConfigError::WouldLose { path: _, lost: _ } => {
            format!("Cannot save settings: {err} Fix or remove them.")
        }
        ConfigError::Dirs(_)
        | ConfigError::Read { path: _, source: _ }
        | ConfigError::Parse { path: _, source: _ }
        | ConfigError::CreateDir { path: _, source: _ }
        | ConfigError::Encode(_)
        | ConfigError::Write { path: _, source: _ } => format!("Cannot save settings: {err}"),
    }
}

#[cfg(test)]
mod tests;
