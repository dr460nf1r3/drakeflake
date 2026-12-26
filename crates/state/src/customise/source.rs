use serde::{Deserialize, Serialize};

use crate::repo::Repo;
use crate::source::{Commit, SourceHash, Tag, Version};

/// Another version of a package, built with the recipe of nixpkgs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceChange {
    pub version: Version,
    pub from: Upstream,
    /// That of the unpacked source, computed by Nix on this machine.
    pub hash: SourceHash,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum Upstream {
    Github { repo: Repo, at: SourceRef },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceRef {
    Tag(Tag),
    Commit(Commit),
}

impl Upstream {
    #[must_use = "only builds the address"]
    pub fn archive(&self) -> String {
        let Self::Github { repo, at } = self;
        let folder = match at {
            SourceRef::Tag(_) => "refs/tags/",
            SourceRef::Commit(_) => "",
        };

        format!(
            "https://github.com/{repo}/archive/{folder}{}.tar.gz",
            at.as_str()
        )
    }
}

impl SourceRef {
    #[must_use = "only reads the text"]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tag(tag) => tag.as_str(),
            Self::Commit(commit) => commit.as_str(),
        }
    }
}
