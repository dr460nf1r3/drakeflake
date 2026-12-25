use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::Section;

const MAX_NAME_BYTES: usize = 256;

/// Shown and searched for, never part of a command or a path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct OpenOption(String);

/// Shown and searched for, never part of a command or a path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct OpenPackage(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadName {
    Option,
    Package,
}

/// It names no path and no command, so the window decides everything else itself.
/// The later fields are left out when unset, because a window of an older version refuses unknown ones.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenRequest {
    pub section: Option<Section>,
    /// The name of a saved flake.
    pub target: Option<String>,
    /// What the window offers to switch to, empty for the system without a specialisation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub specialisation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub option: Option<OpenOption>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package: Option<OpenPackage>,
    /// Whose Home Manager options `option` belongs to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home_user: Option<String>,
    /// Lets a Wayland window take the focus.
    pub token: Option<String>,
}

impl From<Section> for OpenRequest {
    fn from(section: Section) -> Self {
        Self {
            section: Some(section),
            ..Self::default()
        }
    }
}

impl OpenOption {
    #[must_use = "the text is only borrowed"]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl OpenPackage {
    #[must_use = "the text is only borrowed"]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl TryFrom<String> for OpenOption {
    type Error = BadName;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        let valid = !name.trim().is_empty()
            && name.len() <= MAX_NAME_BYTES
            && !name.contains(char::is_control);

        valid.then_some(Self(name)).ok_or(BadName::Option)
    }
}

impl TryFrom<String> for OpenPackage {
    type Error = BadName;

    fn try_from(attr: String) -> Result<Self, Self::Error> {
        let valid = attr.len() <= MAX_NAME_BYTES && attr.split('.').all(is_identifier);

        valid.then_some(Self(attr)).ok_or(BadName::Package)
    }
}

impl FromStr for OpenOption {
    type Err = BadName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        name.to_owned().try_into()
    }
}

impl FromStr for OpenPackage {
    type Err = BadName;

    fn from_str(attr: &str) -> Result<Self, Self::Err> {
        attr.to_owned().try_into()
    }
}

impl fmt::Display for BadName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Option => "not the name of an option",
            Self::Package => "not the attribute of a package",
        })
    }
}

impl core::error::Error for BadName {}

/// Packages such as `0ad` start with a digit, which Nix accepts only in quotes.
fn is_identifier(part: &str) -> bool {
    !part.is_empty()
        && !part.starts_with('-')
        && part
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '\''))
}

#[cfg(test)]
mod tests;
