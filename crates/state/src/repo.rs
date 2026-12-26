use core::fmt;
use core::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::source::BadSource;

const MAX_OWNER: usize = 39;
const MAX_NAME: usize = 100;

/// Both parts passed GitHub's own rules, so they can go into an address.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Repo {
    owner: String,
    name: String,
}

impl Repo {
    #[must_use = "only builds the name"]
    pub fn nixpkgs() -> Self {
        Self {
            owner: "NixOS".to_owned(),
            name: "nixpkgs".to_owned(),
        }
    }

    #[must_use = "only builds the name"]
    pub fn nixos_hardware() -> Self {
        Self {
            owner: "NixOS".to_owned(),
            name: "nixos-hardware".to_owned(),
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
    pub fn owner(&self) -> &str {
        &self.owner
    }

    #[must_use = "only reads the name"]
    pub fn name(&self) -> &str {
        &self.name
    }
}

impl FromStr for Repo {
    type Err = BadSource;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let (owner, name) = text.split_once('/').ok_or(BadSource::Repo)?;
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
            Err(BadSource::Repo)
        }
    }
}

impl TryFrom<String> for Repo {
    type Error = BadSource;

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
