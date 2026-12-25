use core::fmt;

use drakeflake_flake::FlakeError;
use drakeflake_pulls::GithubError;
use drakeflake_render::PackageAttr;
use drakeflake_state::{ModulePath, Origin};

#[derive(Debug)]
pub enum PinsError {
    Github(GithubError),
    Nix(FlakeError),
    BadAnswer(serde_json::Error),
    NoPackage(PackageAttr, Origin),
    NoModule(ModulePath),
    NoModules,
    NoPin(Origin),
    NoSystem,
}

impl PinsError {
    #[must_use = "only inspects the error"]
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::Github(error) => error.is_cancelled(),
            Self::Nix(error) => error.is_cancelled(),
            Self::BadAnswer(_)
            | Self::NoPackage(_, _)
            | Self::NoModule(_)
            | Self::NoModules
            | Self::NoPin(_)
            | Self::NoSystem => false,
        }
    }
}

impl fmt::Display for PinsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Github(error) => error.fmt(f),
            Self::Nix(error) => error.fmt(f),
            Self::BadAnswer(error) => write!(f, "The answer of Nix cannot be read: {error}"),
            Self::NoPackage(attr, origin) => {
                write!(f, "There is no package “{attr}” in {}.", origin.label())
            }
            Self::NoModule(path) => {
                write!(f, "The newest nixos-hardware has no module “{path}”.")
            }
            Self::NoModules => f.write_str("The list of nixos-hardware modules cannot be read."),
            Self::NoPin(origin) => write!(f, "Nothing is taken from {}.", origin.label()),
            Self::NoSystem => f.write_str("No system is loaded."),
        }
    }
}

impl core::error::Error for PinsError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Github(error) => Some(error),
            Self::Nix(error) => Some(error),
            Self::BadAnswer(error) => Some(error),
            Self::NoPackage(_, _)
            | Self::NoModule(_)
            | Self::NoModules
            | Self::NoPin(_)
            | Self::NoSystem => None,
        }
    }
}

impl From<GithubError> for PinsError {
    fn from(error: GithubError) -> Self {
        Self::Github(error)
    }
}

impl From<FlakeError> for PinsError {
    fn from(error: FlakeError) -> Self {
        Self::Nix(error)
    }
}
