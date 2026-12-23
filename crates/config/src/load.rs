use std::io;
use std::path::Path;

use toml::Table;

use crate::error::ConfigError;
use crate::layout::dropped_rules;
use crate::{Config, config_path};

/// What a settings file holds, and what the user should hear about it.
pub struct Read {
    pub config: Config,
    pub notes: Vec<String>,
    pub outdated: bool,
}

/// The settings in use, and what the user should hear about how they were read.
#[derive(Debug, Clone, Default)]
pub struct Loaded {
    pub config: Config,
    pub warning: Option<String>,
    /// The file still has the single `[nix]` table of older versions.
    pub outdated: bool,
}

impl Loaded {
    fn defaults_after(err: &impl core::fmt::Display) -> Self {
        log::warn!("using default settings: {err}");

        Self {
            config: Config::default(),
            warning: Some(format!("Using default settings: {err}")),
            outdated: false,
        }
    }
}

#[must_use = "the loaded configuration and its load error are lost"]
pub fn load() -> Loaded {
    match config_path() {
        Ok(path) => load_at(&path),
        Err(err) => Loaded::defaults_after(&err),
    }
}

fn load_at(path: &Path) -> Loaded {
    match load_with_notes(path) {
        Ok(Read {
            config,
            notes,
            outdated,
        }) => {
            log::debug!("config loaded from {}", path.display());
            Loaded {
                config,
                warning: (!notes.is_empty()).then(|| notes.join(" ")),
                outdated,
            }
        }
        Err(ConfigError::Read { path: _, source }) if source.kind() == io::ErrorKind::NotFound => {
            log::debug!("no config at {}, using defaults", path.display());
            Loaded::default()
        }
        Err(err) => Loaded::defaults_after(&err),
    }
}

pub fn load_from(path: &Path) -> Result<Config, ConfigError> {
    load_with_notes(path).map(|read| read.config)
}

pub fn load_with_notes(path: &Path) -> Result<Read, ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_owned(),
        source,
    })?;

    let config: Config = toml::from_str(&text).map_err(|source| ConfigError::Parse {
        path: path.to_owned(),
        source,
    })?;

    let file: Table = toml::from_str(&text).unwrap_or_default();
    let mut notes = dropped_rules(&text);
    notes.extend(unknown_active(&file, &config));

    for note in &notes {
        log::warn!("{note}");
    }

    Ok(Read {
        config,
        notes,
        outdated: file.contains_key("nix"),
    })
}

fn unknown_active(file: &Table, config: &Config) -> Option<String> {
    let wanted = file.get("active")?.as_str()?;
    let loaded = config.targets.active().name.as_str();

    (wanted != loaded)
        .then(|| format!("There is no target named \"{wanted}\". Loading \"{loaded}\" instead."))
}

#[cfg(test)]
mod tests;
