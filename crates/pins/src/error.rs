use drakeflake_flake::FlakeError;
use drakeflake_pulls::GithubError;
use drakeflake_render::PackageAttr;
use drakeflake_state::{BadSource, ModulePath, Origin};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PinsError {
    #[error("{0}")]
    Github(#[from] GithubError),
    #[error("{0}")]
    Nix(#[from] FlakeError),
    #[error("The answer of Nix cannot be used: {0}")]
    BadHash(#[source] BadSource),
    #[error("There is no package “{0}” in {origin}.", origin = .1.label())]
    NoPackage(PackageAttr, Origin),
    #[error("The newest nixos-hardware has no module “{0}”.")]
    NoModule(ModulePath),
    #[error("The list of nixos-hardware modules cannot be read.")]
    NoModules,
    #[error("Nothing is taken from {}.", .0.label())]
    NoPin(Origin),
}

impl PinsError {
    #[must_use = "only inspects the error"]
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::Github(error) => error.is_cancelled(),
            Self::Nix(error) => error.is_cancelled(),
            Self::BadHash(_)
            | Self::NoPackage(_, _)
            | Self::NoModule(_)
            | Self::NoModules
            | Self::NoPin(_) => false,
        }
    }
}
