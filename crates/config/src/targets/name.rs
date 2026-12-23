use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Serialize};

const MAX_CHARS: usize = 40;
const FALLBACK: &str = "System";

/// Trimmed, 1 to 40 characters, without control characters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub struct TargetName(String);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadTargetName {
    Empty,
    TooLong,
    ControlCharacter,
}

impl TargetName {
    #[must_use = "only reads the name"]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The last folder of the flake path, `infra` for `git+file:///srv/infra?ref=main`.
    #[must_use = "only suggests a name"]
    pub fn for_flake(flake: &str) -> Self {
        let path = flake.split(['?', '#']).next().unwrap_or_default();
        let folder = path.trim_end_matches('/').rsplit('/').next();

        folder
            .and_then(|folder| folder.parse().ok())
            .unwrap_or_else(|| Self(FALLBACK.to_owned()))
    }

    /// `infra 2` for `infra`, shortened where the number would not fit.
    pub(super) fn numbered(&self, number: usize) -> Self {
        let suffix = format!(" {number}");
        let room = MAX_CHARS.saturating_sub(suffix.len());
        let base: String = self.0.chars().take(room).collect();

        Self(format!("{}{suffix}", base.trim_end()))
    }
}

impl FromStr for TargetName {
    type Err = BadTargetName;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let name = name.trim();

        if name.is_empty() {
            return Err(BadTargetName::Empty);
        }

        if name.chars().count() > MAX_CHARS {
            return Err(BadTargetName::TooLong);
        }

        if name.chars().any(char::is_control) {
            return Err(BadTargetName::ControlCharacter);
        }

        Ok(Self(name.to_owned()))
    }
}

impl TryFrom<String> for TargetName {
    type Error = BadTargetName;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        name.parse()
    }
}

impl From<TargetName> for String {
    fn from(name: TargetName) -> Self {
        name.0
    }
}

impl fmt::Display for TargetName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for BadTargetName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("The target needs a name."),
            Self::TooLong => write!(f, "The name can have at most {MAX_CHARS} characters."),
            Self::ControlCharacter => {
                f.write_str("The name cannot contain line breaks or other control characters.")
            }
        }
    }
}

impl core::error::Error for BadTargetName {}

#[cfg(test)]
mod tests;
