use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Serialize};

const MAX_OWNER: usize = 39;
const MAX_NAME: usize = 100;
const COMMIT_LEN: usize = 40;

/// Both parts passed GitHub's own rules, so they can go into an address.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Repo {
    owner: String,
    name: String,
}

/// A full SHA-1 in lower case.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Commit(String);

/// What the user typed to name a pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PullReference {
    /// Only a number, which means nixpkgs.
    Number(u32),
    Address(Repo, u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadReference {
    Pull,
    Repo,
    Commit,
}

impl Repo {
    #[must_use = "only builds the name"]
    pub fn nixpkgs() -> Self {
        Self {
            owner: "NixOS".to_owned(),
            name: "nixpkgs".to_owned(),
        }
    }

    /// `None` for an address outside github.com.
    #[must_use = "only reads the address"]
    pub fn from_web_url(url: &str) -> Option<Self> {
        url.strip_prefix("https://github.com/")?.parse().ok()
    }

    /// GitHub ignores the case of both parts.
    #[must_use = "only compares the names"]
    pub fn is(&self, other: &Self) -> bool {
        self.owner.eq_ignore_ascii_case(&other.owner) && self.name.eq_ignore_ascii_case(&other.name)
    }

    #[must_use = "only reads the name"]
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl FromStr for Repo {
    type Err = BadReference;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (owner, name) = text.split_once('/').ok_or(BadReference::Repo)?;
        let name = name.strip_suffix(".git").unwrap_or(name);

        let owner_fits = (1..=MAX_OWNER).contains(&owner.len())
            && !owner.starts_with('-')
            && owner
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');

        let name_fits = (1..=MAX_NAME).contains(&name.len())
            && !matches!(name, "." | "..")
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'));

        if owner_fits && name_fits {
            Ok(Self {
                owner: owner.to_owned(),
                name: name.to_owned(),
            })
        } else {
            Err(BadReference::Repo)
        }
    }
}

impl TryFrom<String> for Repo {
    type Error = BadReference;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Repo> for String {
    fn from(repo: Repo) -> Self {
        repo.to_string()
    }
}

impl fmt::Display for Repo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.owner, self.name)
    }
}

impl Commit {
    #[must_use = "only reads the commit"]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for Commit {
    type Err = BadReference;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text.len() == COMMIT_LEN && text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            Ok(Self(text.to_ascii_lowercase()))
        } else {
            Err(BadReference::Commit)
        }
    }
}

impl TryFrom<String> for Commit {
    type Error = BadReference;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Commit> for String {
    fn from(commit: Commit) -> Self {
        commit.0
    }
}

impl fmt::Display for Commit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for PullReference {
    type Err = BadReference;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.trim();

        if let Ok(number) = pull_number(text.strip_prefix('#').unwrap_or(text)) {
            return Ok(Self::Number(number));
        }

        let address = text
            .strip_prefix("https://")
            .or_else(|| text.strip_prefix("http://"))
            .unwrap_or(text);

        let address = address.strip_prefix("www.").unwrap_or(address);

        let (repo, number) = match address.strip_prefix("github.com/") {
            Some(path) => {
                let (repo, rest) = path.split_once("/pull/").ok_or(BadReference::Pull)?;
                let number = rest
                    .split(['/', '?', '#'])
                    .next()
                    .ok_or(BadReference::Pull)?;

                (repo, number)
            }
            None => address.split_once('#').ok_or(BadReference::Pull)?,
        };

        let repo = repo.parse().or(Err(BadReference::Pull))?;

        Ok(Self::Address(repo, pull_number(number)?))
    }
}

impl fmt::Display for BadReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Pull => {
                "Enter a number such as 605218, or an address such as https://github.com/NixOS/nixpkgs/pull/605218."
            }
            Self::Repo => "This is not the name of a GitHub repository.",
            Self::Commit => "This is not a full commit hash.",
        })
    }
}

impl core::error::Error for BadReference {}

/// `parse` alone would accept a leading `+`.
fn pull_number(text: &str) -> Result<u32, BadReference> {
    let digits = text.bytes().all(|byte| byte.is_ascii_digit());

    text.parse()
        .ok()
        .filter(|number| digits && *number > 0)
        .ok_or(BadReference::Pull)
}

/// Whether the name can go into an address and a `git` argument.
pub fn is_branch(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(['-', '/'])
        && !name.contains("..")
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'/'))
}

#[cfg(test)]
mod tests;
