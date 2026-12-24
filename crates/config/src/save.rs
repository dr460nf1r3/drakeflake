use std::path::Path;

use drakeflake_fs::atomic_write;
use toml::{Table, Value};

use crate::error::ConfigError;
use crate::layout::dropped_rules;
use crate::{Config, Nix};

pub fn save_to(config: &Config, path: &Path) -> Result<(), ConfigError> {
    write_config(config, path)
        .inspect(|()| log::debug!("config saved to {}", path.display()))
        .inspect_err(|err| log::error!("cannot save config: {err}"))
}

fn write_config(config: &Config, path: &Path) -> Result<(), ConfigError> {
    refuse_to_replace_broken(path)?;

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|source| ConfigError::CreateDir {
            path: parent.to_owned(),
            source,
        })?;
    }

    let text = toml::to_string_pretty(config).map_err(ConfigError::Encode)?;

    atomic_write(path, &text).map_err(|source| ConfigError::Write {
        path: path.to_owned(),
        source,
    })
}

fn refuse_to_replace_broken(path: &Path) -> Result<(), ConfigError> {
    match std::fs::read_to_string(path) {
        Ok(text) => refuse_to_lose_settings(&text, path),
        // A parent that is no directory fails later with a clearer message.
        Err(err)
            if matches!(
                err.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(())
        }
        Err(source) => Err(ConfigError::UnreadableExisting {
            path: path.to_owned(),
            source,
        }),
    }
}

/// Saving writes only what was understood, so anything else in the file would be lost.
fn refuse_to_lose_settings(text: &str, path: &Path) -> Result<(), ConfigError> {
    let config =
        toml::from_str::<Config>(text).map_err(|source| ConfigError::UnparsableExisting {
            path: path.to_owned(),
            source,
        })?;

    let mut lost = dropped_rules(text);
    lost.extend(
        unknown_keys(text, &config)
            .into_iter()
            .map(|key| format!("Unknown setting {key} in config.toml.")),
    );

    if lost.is_empty() {
        return Ok(());
    }

    Err(ConfigError::WouldLose {
        path: path.to_owned(),
        lost,
    })
}

fn unknown_keys(text: &str, config: &Config) -> Vec<String> {
    let (Ok(file), Ok(Value::Table(mut known))) =
        (toml::from_str::<Table>(text), Value::try_from(config))
    else {
        return Vec::new();
    };

    // Read into the targets, so a save drops it without losing anything.
    if let Some(Ok(nix)) = file.get("nix").cloned().map(Value::try_into::<Nix>)
        && let Ok(nix) = Value::try_from(nix)
    {
        known.insert("nix".to_owned(), nix);
    }

    let mut found = Vec::new();
    collect_unknown(&file, &known, "", &mut found);

    found
}

/// Such as `[fleet.deploy.flakes]` without an entry, which a save leaves out.
fn is_empty(value: &Value) -> bool {
    match value {
        Value::Array(items) => items.is_empty(),
        Value::Table(fields) => fields.is_empty(),
        Value::String(_)
        | Value::Integer(_)
        | Value::Float(_)
        | Value::Boolean(_)
        | Value::Datetime(_) => false,
    }
}

fn collect_unknown(file: &Table, known: &Table, prefix: &str, found: &mut Vec<String>) {
    for (key, value) in file {
        let name = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };

        match (value, known.get(key)) {
            (value, None) if is_empty(value) => {}
            (_, None) => found.push(name),
            (Value::Table(inner), Some(Value::Table(known_inner))) => {
                collect_unknown(inner, known_inner, &name, found);
            }
            (Value::Array(items), Some(Value::Array(known_items)))
                if items.len() == known_items.len() =>
            {
                for (index, pair) in items.iter().zip(known_items).enumerate() {
                    if let (Value::Table(inner), Value::Table(known_inner)) = pair {
                        let entry = format!("{name}[{}]", index + 1);
                        collect_unknown(inner, known_inner, &entry, found);
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
