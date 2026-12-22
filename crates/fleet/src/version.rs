use core::fmt;
use core::str::FromStr;

use crate::error::FleetError;

/// The oldest colmena whose argv and output DrakeFlake knows. There is no code for older ones.
pub const MINIMUM: Version = Version {
    major: 0,
    minor: 6,
    patch: 0,
    pre: None,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
    /// The text after `-`, such as `pre`. A pre-release sorts below its release.
    pre: Option<String>,
}

impl Version {
    #[must_use = "only compares the version"]
    pub fn is_supported(&self) -> bool {
        let triple = (self.major, self.minor, self.patch);
        let minimum = (MINIMUM.major, MINIMUM.minor, MINIMUM.patch);

        triple > minimum || (triple == minimum && self.pre.is_none())
    }

    /// Reads the output of `colmena --version`, for example `Colmena 0.7.0-pre`.
    pub fn from_output(output: &str) -> Result<Self, FleetError> {
        let unknown = || FleetError::UnknownVersion(first_line(output));

        output
            .split_whitespace()
            .skip_while(|word| !word.eq_ignore_ascii_case("colmena"))
            .nth(1)
            .ok_or_else(unknown)?
            .parse()
            .map_err(|_number: FleetError| unknown())
    }
}

impl FromStr for Version {
    type Err = FleetError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let unknown = || FleetError::UnknownVersion(first_line(text));
        let (numbers, pre) = text
            .split_once('-')
            .map_or((text, None), |(numbers, pre)| (numbers, Some(pre)));

        let mut parts = numbers.split('.').map(str::parse::<u32>);
        let mut next = || parts.next().and_then(Result::ok).ok_or_else(unknown);

        let version = Self {
            major: next()?,
            minor: next()?,
            patch: next()?,
            pre: pre.filter(|pre| !pre.is_empty()).map(str::to_owned),
        };

        if parts.next().is_some() {
            return Err(unknown());
        }

        Ok(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;

        self.pre.as_ref().map_or(Ok(()), |pre| write!(f, "-{pre}"))
    }
}

/// Program output shown in a message, cut so a hostile binary cannot flood the page.
fn first_line(output: &str) -> String {
    const MAX_CHARS: usize = 80;

    output
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
        .chars()
        .take(MAX_CHARS)
        .collect()
}

#[cfg(test)]
mod tests;
