use core::fmt;
use core::str::FromStr;

use drakeflake_state::{InputMode, ManagedOption, Priority};
use serde::{Deserialize, Deserializer, de};
use serde_json::Value;
use thiserror::Error;

use crate::{FileError, ManagedOptionExt as _};

#[derive(Debug, Error)]
pub enum StageError {
    #[error("No option selected")]
    NoOption,
    #[error("Invalid settings: {0}")]
    InvalidSettings(#[source] serde_json::Error),
    #[error("Unknown input mode \"{0}\"")]
    UnknownMode(String),
    #[error("{0}")]
    Option(#[source] FileError),
    #[error("{0}")]
    Package(#[source] drakeflake_validate::InputError),
    #[error("{0}")]
    Customised(#[source] FileError),
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SettingsInput {
    #[serde(deserialize_with = "blank_as_none")]
    mode: Option<InputMode>,
    #[serde(deserialize_with = "blank_as_none")]
    priority: Option<Priority>,
    host: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PriorityChoices {
    pub choices: Vec<Priority>,
    pub implicit: Priority,
}

impl TryFrom<&Value> for SettingsInput {
    type Error = StageError;

    fn try_from(value: &Value) -> Result<Self, Self::Error> {
        if value.is_null() {
            return Ok(Self::default());
        }

        Self::deserialize(value).map_err(StageError::InvalidSettings)
    }
}

impl SettingsInput {
    pub fn apply(self, name: &str, mut option: ManagedOption) -> Result<ManagedOption, StageError> {
        option.mode = self.mode.unwrap_or_default();
        option.priority = self.priority;
        let host = self.host.trim();
        option.host = (!host.is_empty()).then(|| host.into());

        option.check_settings(name).map_err(StageError::Option)?;
        Ok(option.normalized())
    }
}

pub fn parse_mode(text: &str) -> Result<InputMode, StageError> {
    match text {
        "" => Ok(InputMode::Typed),
        _ => text
            .parse()
            .map_err(|error: drakeflake_state::UnknownMode| StageError::UnknownMode(error.0)),
    }
}

/// The settings page sends an empty string for a choice it leaves unset.
fn blank_as_none<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr,
    T::Err: fmt::Display,
{
    let text = String::deserialize(deserializer)?;

    if text.is_empty() {
        Ok(None)
    } else {
        text.parse().map(Some).map_err(de::Error::custom)
    }
}

#[must_use = "only derives the choices"]
pub fn priority_choices(type_name: &str, input: &str, mode: InputMode) -> PriorityChoices {
    let option = ManagedOption {
        mode,
        ..ManagedOption::typed(type_name, input)
    };

    PriorityChoices {
        choices: option.priority_choices(),
        implicit: option.implicit_priority(),
    }
}
