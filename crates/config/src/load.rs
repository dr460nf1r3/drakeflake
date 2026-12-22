use std::path::Path;

use crate::error::ConfigError;
use crate::layout::dropped_rules;
use crate::{Config, config_path};

/// The settings in use, and what the user should hear about how they were read.
#[derive(Debug, Clone, Default)]
pub struct Loaded {
    pub config: Config,
    pub warning: Option<String>,
}

impl Loaded {
    fn defaults_after(err: &impl std::fmt::Display) -> Self {
        log::warn!("using default settings: {err}");

        Self {
            config: Config::default(),
            warning: Some(format!("Using default settings: {err}")),
        }
    }
}

#[must_use = "the loaded configuration and its load error are lost"]
pub fn load() -> Loaded {
    let path = match config_path() {
        Ok(path) => path,
        Err(err) => return Loaded::defaults_after(&err),
    };

    if !path.exists() {
        log::debug!("no config at {}, using defaults", path.display());
        return Loaded::default();
    }

    match load_with_notes(&path) {
        Ok((config, notes)) => {
            log::debug!("config loaded from {}", path.display());
            Loaded {
                config,
                warning: (!notes.is_empty()).then(|| notes.join(" ")),
            }
        }
        Err(err) => Loaded::defaults_after(&err),
    }
}

pub fn load_from(path: &Path) -> Result<Config, ConfigError> {
    load_with_notes(path).map(|(config, _)| config)
}

pub fn load_with_notes(path: &Path) -> Result<(Config, Vec<String>), ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_owned(),
        source,
    })?;

    let config = toml::from_str(&text).map_err(|source| ConfigError::Parse {
        path: path.to_owned(),
        source,
    })?;

    let notes = dropped_rules(&text);

    for note in &notes {
        log::warn!("{note}");
    }

    Ok((config, notes))
}
