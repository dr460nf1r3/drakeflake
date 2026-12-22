use core::fmt;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "String")]
pub enum InputKind {
    /// The lock names no fetcher type.
    #[default]
    Untyped,
    Github,
    Gitlab,
    Sourcehut,
    Git,
    Path,
    Tarball,
    File,
    Indirect,
    /// Holds the path of the followed input, such as `nixpkgs` or `hm/nixpkgs`.
    Follows(String),
    Other(String),
}

impl InputKind {
    #[must_use = "only names the kind"]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Github => "github",
            Self::Gitlab => "gitlab",
            Self::Sourcehut => "sourcehut",
            Self::Git => "git",
            Self::Path => "path",
            Self::Tarball => "tarball",
            Self::File => "file",
            Self::Indirect => "indirect",
            Self::Follows(_) => "follows",
            Self::Untyped => "",
            Self::Other(name) => name,
        }
    }

    #[must_use = "only reads the kind"]
    pub fn follows(&self) -> Option<&str> {
        match self {
            Self::Follows(path) => Some(path),
            Self::Untyped
            | Self::Github
            | Self::Gitlab
            | Self::Sourcehut
            | Self::Git
            | Self::Path
            | Self::Tarball
            | Self::File
            | Self::Indirect
            | Self::Other(_) => None,
        }
    }

    #[must_use = "only classifies the kind"]
    pub const fn is_forge(&self) -> bool {
        matches!(self, Self::Github | Self::Gitlab | Self::Sourcehut)
    }
}

impl From<&str> for InputKind {
    fn from(name: &str) -> Self {
        match name {
            "github" => Self::Github,
            "gitlab" => Self::Gitlab,
            "sourcehut" => Self::Sourcehut,
            "git" => Self::Git,
            "path" => Self::Path,
            "tarball" => Self::Tarball,
            "file" => Self::File,
            "indirect" => Self::Indirect,
            "" => Self::Untyped,
            other => Self::Other(other.to_owned()),
        }
    }
}

impl fmt::Display for InputKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<String> for InputKind {
    fn from(name: String) -> Self {
        Self::from(name.as_str())
    }
}

impl From<InputKind> for String {
    fn from(kind: InputKind) -> Self {
        kind.as_str().to_owned()
    }
}

#[cfg(test)]
mod tests;
