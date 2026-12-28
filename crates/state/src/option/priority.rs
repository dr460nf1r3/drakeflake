use core::fmt;
use core::str::FromStr;

use serde::de::IntoDeserializer as _;
use serde::de::value::Error as ValueError;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Priority {
    Default,
    Normal,
    Override,
    Force,
    Merge,
    Before,
    After,
    Replace,
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown priority \"{0}\"")]
pub struct UnknownPriority(pub String);

impl FromStr for Priority {
    type Err = UnknownPriority;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let read: Result<_, ValueError> = Self::deserialize(name.into_deserializer());

        read.map_err(|_unknown| UnknownPriority(name.to_owned()))
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum InputMode {
    #[default]
    Typed,
    Expression,
}

impl InputMode {
    #[must_use = "only checks the variant"]
    pub const fn is_typed(&self) -> bool {
        matches!(self, Self::Typed)
    }
}

impl fmt::Display for InputMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("unknown input mode \"{0}\"")]
pub struct UnknownMode(pub String);

impl FromStr for InputMode {
    type Err = UnknownMode;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let read: Result<_, ValueError> = Self::deserialize(name.into_deserializer());

        read.map_err(|_unknown| UnknownMode(name.to_owned()))
    }
}
