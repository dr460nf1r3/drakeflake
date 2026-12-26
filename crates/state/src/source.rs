//! Packages and modules from another source, pinned by revision and hash.

use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Serialize};

macro_rules! checked_text {
    ($name:ident, $error:expr, $check:expr) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl $name {
            #[must_use = "only reads the text"]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl FromStr for $name {
            type Err = BadSource;

            fn from_str(text: &str) -> Result<Self, Self::Err> {
                if $check(text) {
                    Ok(Self(text.to_owned()))
                } else {
                    Err($error)
                }
            }
        }

        impl TryFrom<String> for $name {
            type Error = BadSource;

            fn try_from(text: String) -> Result<Self, Self::Error> {
                text.parse()
            }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self {
                value.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

const COMMIT_LEN: usize = 40;
const HASH_PREFIX: &str = "sha256-";
/// The base64 of 32 bytes without its padding.
const HASH_DIGITS: usize = 43;
const MAX_NOTE: usize = 200;
const MAX_VERSION: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadSource {
    Commit,
    Hash,
    Channel,
    Module,
    Origin,
    Repo,
    Tag,
    Version,
}

checked_text!(Commit, BadSource::Commit, is_commit);
checked_text!(SourceHash, BadSource::Hash, is_hash);
checked_text!(Channel, BadSource::Channel, is_channel);
checked_text!(ModulePath, BadSource::Module, is_module_path);
checked_text!(Tag, BadSource::Tag, is_tag);
checked_text!(Version, BadSource::Version, is_version);

/// Where the newest commit of a source is found.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Origin {
    Pull(u32),
    Channel(Channel),
    Revision(Commit),
    Hardware,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    pub rev: Commit,
    pub hash: SourceHash,
    /// When the revision was committed, in seconds since the epoch.
    pub date: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedPackage {
    pub from: Origin,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

impl Commit {
    #[must_use = "only shortens the text"]
    pub fn short(&self) -> &str {
        self.0.get(..7).unwrap_or(&self.0)
    }
}

impl Origin {
    #[must_use = "only names the repository"]
    pub const fn repository(&self) -> &'static str {
        match self {
            Self::Pull(_) | Self::Channel(_) | Self::Revision(_) => "NixOS/nixpkgs",
            Self::Hardware => "NixOS/nixos-hardware",
        }
    }

    #[must_use = "only builds the address"]
    pub fn archive(&self, rev: &Commit) -> String {
        format!(
            "https://github.com/{}/archive/{rev}.tar.gz",
            self.repository()
        )
    }

    /// The name of the source in the generated file.
    #[must_use = "only builds the name"]
    pub fn attr(&self) -> String {
        match self {
            Self::Pull(number) => format!("pr-{number}"),
            Self::Channel(name) => name.to_string(),
            Self::Revision(rev) => format!("rev-{rev}"),
            Self::Hardware => "nixos-hardware".to_owned(),
        }
    }

    #[must_use = "only builds the label"]
    pub fn label(&self) -> String {
        match self {
            Self::Pull(number) => format!("nixpkgs #{number}"),
            Self::Channel(name) => name.to_string(),
            Self::Revision(rev) => format!("nixpkgs {}", rev.short()),
            Self::Hardware => "nixos-hardware".to_owned(),
        }
    }
}

impl PinnedPackage {
    #[must_use = "only builds the entry"]
    pub fn new(from: Origin, note: &str) -> Self {
        let line: String = note
            .trim()
            .chars()
            .filter(|ch| !ch.is_control())
            .take(MAX_NOTE)
            .collect();

        Self { from, note: line }
    }
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pull(number) => write!(f, "pull:{number}"),
            Self::Channel(name) => write!(f, "channel:{name}"),
            Self::Revision(rev) => write!(f, "revision:{rev}"),
            Self::Hardware => f.write_str("hardware"),
        }
    }
}

impl FromStr for Origin {
    type Err = BadSource;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.split_once(':') {
            None if text == "hardware" => Ok(Self::Hardware),
            Some(("pull", number)) => number.parse().map(Self::Pull).or(Err(BadSource::Origin)),
            Some(("channel", name)) => name.parse().map(Self::Channel),
            Some(("revision", rev)) => rev.parse().map(Self::Revision),
            _ => Err(BadSource::Origin),
        }
    }
}

impl TryFrom<String> for Origin {
    type Error = BadSource;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Origin> for String {
    fn from(origin: Origin) -> Self {
        origin.to_string()
    }
}

impl fmt::Display for BadSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Commit => "This is not a full commit hash.",
            Self::Hash => "This is not a SHA-256 hash.",
            Self::Channel => "This is not a channel of nixpkgs.",
            Self::Module => "This is not a path of a module.",
            Self::Origin => "This is not a source of packages.",
            Self::Repo => "This is not the name of a GitHub repository.",
            Self::Tag => "This is not the name of a tag or a full commit hash.",
            Self::Version => "This is not a version.",
        })
    }
}

impl core::error::Error for BadSource {}

fn is_commit(text: &str) -> bool {
    text.len() == COMMIT_LEN
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

fn is_hash(text: &str) -> bool {
    text.strip_prefix(HASH_PREFIX)
        .and_then(|rest| rest.strip_suffix('='))
        .is_some_and(|digits| {
            digits.len() == HASH_DIGITS
                && digits
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/'))
        })
}

fn is_channel(text: &str) -> bool {
    text == "master"
        || (["nixos-", "nixpkgs-", "release-"]
            .iter()
            .any(|prefix| text.starts_with(prefix))
            && !text.contains("..")
            && text
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.')))
}

/// The tag becomes part of an address and an argument of `git`.
fn is_tag(text: &str) -> bool {
    text.len() <= MAX_VERSION
        && !text.contains("..")
        && text
            .split('/')
            .all(|part| part.starts_with(|ch: char| ch.is_ascii_alphanumeric()))
        && text.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'+' | b'@' | b'/')
        })
}

fn is_version(text: &str) -> bool {
    text.len() <= MAX_VERSION
        && text.starts_with(|ch: char| ch.is_ascii_digit())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'+'))
}

fn is_module_path(text: &str) -> bool {
    text.split('/').all(|part| {
        !part.is_empty()
            && !part.starts_with(['.', '-'])
            && part.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'+')
            })
    })
}

#[cfg(test)]
mod tests;
