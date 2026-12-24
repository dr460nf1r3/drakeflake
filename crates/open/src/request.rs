use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Serialize};

/// The pages a request may open, named as in `sections.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "&'static str")]
pub enum Section {
    Changes,
    Inputs,
    Generations,
    Cleanup,
    Vulnerabilities,
    Upgrade,
    Pulls,
    Fleet,
    History,
    Log,
}

/// It names no path and no command, so the window decides everything else itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenRequest {
    pub section: Option<Section>,
    /// The name of a saved flake.
    pub target: Option<String>,
    /// What the window offers to switch to, empty for the system without a specialisation.
    /// Left out when unset, because a window of an older version refuses unknown fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub specialisation: Option<String>,
    /// Lets a Wayland window take the focus.
    pub token: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownSection(String);

impl Section {
    pub const ALL: [Self; 10] = [
        Self::Changes,
        Self::Inputs,
        Self::Generations,
        Self::Cleanup,
        Self::Vulnerabilities,
        Self::Upgrade,
        Self::Pulls,
        Self::Fleet,
        Self::History,
        Self::Log,
    ];

    #[must_use = "only names the page"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Changes => "changes",
            Self::Inputs => "inputs",
            Self::Generations => "generations",
            Self::Cleanup => "cleanup",
            Self::Vulnerabilities => "vulnerabilities",
            Self::Upgrade => "upgrade",
            Self::Pulls => "pulls",
            Self::Fleet => "fleet",
            Self::History => "history",
            Self::Log => "log",
        }
    }
}

impl From<Section> for &'static str {
    fn from(section: Section) -> Self {
        section.as_str()
    }
}

impl FromStr for Section {
    type Err = UnknownSection;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|section| section.as_str() == name)
            .ok_or_else(|| UnknownSection(name.to_owned()))
    }
}

impl TryFrom<String> for Section {
    type Error = UnknownSection;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        name.parse()
    }
}

impl From<Section> for OpenRequest {
    fn from(section: Section) -> Self {
        Self {
            section: Some(section),
            ..Self::default()
        }
    }
}

impl fmt::Display for UnknownSection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no page named \"{}\"", self.0)
    }
}

impl core::error::Error for UnknownSection {}

#[cfg(test)]
mod tests;
