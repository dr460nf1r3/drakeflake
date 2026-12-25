//! Modules of other flakes, which are inputs of the user's flake.

use core::fmt;
use core::str::FromStr;

use serde::de::IntoDeserializer as _;
use serde::de::value::Error as ValueError;
use serde::{Deserialize, Serialize};

use crate::source::BadSource;

const MAX_NAME: usize = 200;

/// Named as the outputs of the flake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ModuleOutput {
    NixosModules,
    DarwinModules,
    HomeModules,
    HomeManagerModules,
}

/// Prints and parses as `<input>:<kind>:<name>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "Unchecked")]
pub struct FlakeModule {
    input: String,
    kind: ModuleOutput,
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Unchecked {
    input: String,
    kind: ModuleOutput,
    name: String,
}

impl ModuleOutput {
    #[must_use = "only checks the variant"]
    pub const fn is_home(self) -> bool {
        matches!(self, Self::HomeModules | Self::HomeManagerModules)
    }
}

impl FlakeModule {
    #[must_use = "only reads the name"]
    pub fn input(&self) -> &str {
        &self.input
    }

    #[must_use = "only reads the kind"]
    pub const fn kind(&self) -> ModuleOutput {
        self.kind
    }

    #[must_use = "only reads the name"]
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for ModuleOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.serialize(f)
    }
}

impl TryFrom<Unchecked> for FlakeModule {
    type Error = BadSource;

    fn try_from(Unchecked { input, kind, name }: Unchecked) -> Result<Self, Self::Error> {
        if is_input(&input) && is_name(&name) {
            Ok(Self { input, kind, name })
        } else {
            Err(BadSource::Module)
        }
    }
}

impl fmt::Display for FlakeModule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}:{}", self.input, self.kind, self.name)
    }
}

impl FromStr for FlakeModule {
    type Err = BadSource;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut parts = text.splitn(3, ':');
        let mut part = || parts.next().ok_or(BadSource::Module);

        let input = part()?.to_owned();
        let kind: Result<_, ValueError> = ModuleOutput::deserialize(part()?.into_deserializer());

        Self::try_from(Unchecked {
            input,
            kind: kind.or(Err(BadSource::Module))?,
            name: part()?.to_owned(),
        })
    }
}

fn is_input(text: &str) -> bool {
    text.starts_with(|first: char| first.is_ascii_alphanumeric() || first == '_')
        && text.len() <= MAX_NAME
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

fn is_name(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_NAME && !text.contains(char::is_control)
}

#[cfg(test)]
mod tests;
