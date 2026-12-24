use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SpecialisationName(String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidSpecialisation(String);

impl SpecialisationName {
    #[must_use = "the text is only borrowed"]
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }

    #[must_use = "only builds the name"]
    pub fn option_path(&self, option: &str) -> String {
        format!("specialisation.{self}.configuration.{option}")
    }
}

impl TryFrom<String> for SpecialisationName {
    type Error = InvalidSpecialisation;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        let valid = name.starts_with(|first: char| first.is_ascii_alphabetic())
            && name
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'));

        if valid {
            Ok(Self(name))
        } else {
            Err(InvalidSpecialisation(name))
        }
    }
}

impl FromStr for SpecialisationName {
    type Err = InvalidSpecialisation;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        name.to_owned().try_into()
    }
}

impl From<SpecialisationName> for String {
    fn from(name: SpecialisationName) -> Self {
        name.0
    }
}

impl fmt::Display for SpecialisationName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Display for InvalidSpecialisation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "\"{}\" cannot name a specialisation. Start with a letter and use only letters, digits, - and _.",
            self.0
        )
    }
}

impl core::error::Error for InvalidSpecialisation {}

#[cfg(test)]
mod tests;
