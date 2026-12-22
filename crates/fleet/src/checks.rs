//! Checked forms of the text that a hive or a node hands back before it reaches an argv.

use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Serialize};

const STORE: &str = "/nix/store/";
const HASH_CHARS: usize = 32;
/// Nix's base32 alphabet, which leaves out `e`, `o`, `t` and `u`.
const BASE32: &str = "0123456789abcdfghijklmnpqrsvwxyz";
/// colmena reads these in `--on` as a list, a tag, a glob or a separator.
const SELECTOR_CHARS: [char; 5] = [',', '@', '*', '?', '['];
const UNIT_SUFFIXES: [&str; 11] = [
    ".service",
    ".socket",
    ".target",
    ".timer",
    ".mount",
    ".automount",
    ".swap",
    ".path",
    ".slice",
    ".scope",
    ".device",
];
const MAX_UNIT_CHARS: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refused;

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("refused as unsafe")
    }
}

impl core::error::Error for Refused {}

/// `/nix/store/<32 base32 chars>-<name>`, with nothing after the name. A stored path is checked again when read.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct StorePath(String);

impl StorePath {
    #[must_use = "only reads the path"]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for StorePath {
    type Err = Refused;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let rest = text.strip_prefix(STORE).ok_or(Refused)?;
        let (hash, name) = rest.split_at_checked(HASH_CHARS).ok_or(Refused)?;
        let name = name.strip_prefix('-').ok_or(Refused)?;

        let hash_ok = hash.chars().all(|ch| BASE32.contains(ch));
        let name_ok = !name.is_empty()
            && !name.starts_with('.')
            && name
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || "+-._?=".contains(ch));

        if hash_ok && name_ok {
            Ok(Self(text.to_owned()))
        } else {
            Err(Refused)
        }
    }
}

impl TryFrom<String> for StorePath {
    type Error = Refused;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<StorePath> for String {
    fn from(path: StorePath) -> Self {
        path.0
    }
}

impl fmt::Display for StorePath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A systemd unit name with a known suffix, as `journalctl -u` takes it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnitName(String);

impl UnitName {
    #[must_use = "only reads the name"]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for UnitName {
    type Err = Refused;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let chars_ok = text
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ":_.@\\-".contains(ch));

        let suffix_ok = UNIT_SUFFIXES
            .iter()
            .any(|suffix| text.len() > suffix.len() && text.ends_with(suffix));

        if chars_ok && suffix_ok && text.len() <= MAX_UNIT_CHARS && !text.starts_with('-') {
            Ok(Self(text.to_owned()))
        } else {
            Err(Refused)
        }
    }
}

/// A node name that colmena's `--on` reads as exactly that node.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct NodeName(String);

impl NodeName {
    #[must_use = "only reads the name"]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for NodeName {
    type Err = Refused;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let unsafe_char =
            |ch: char| ch.is_whitespace() || ch.is_control() || SELECTOR_CHARS.contains(&ch);

        if text.is_empty() || text.starts_with('-') || text.chars().any(unsafe_char) {
            Err(Refused)
        } else {
            Ok(Self(text.to_owned()))
        }
    }
}

/// The value of `--on` for exactly these nodes.
#[must_use = "the selector is only built"]
pub fn selector(names: &[NodeName]) -> String {
    names
        .iter()
        .map(NodeName::as_str)
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(test)]
mod tests;
