use drakeflake_exec::ExecError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ClosureError {
    /// Neither a running system nor a profile of this user exists.
    #[error("This machine runs no NixOS or nix-darwin system.")]
    NoSystem,
    #[error("{0}")]
    Run(#[from] ExecError),
    /// The last line `nix` printed.
    #[error("{0}")]
    Nix(String),
    /// Nix found no file with the reference.
    #[error("Nix found no file that holds the reference.")]
    NoEvidence,
    #[error("Nix gave an unexpected answer: {0}")]
    BadAnswer(#[source] serde_json::Error),
    /// The folder of the kept links cannot be created.
    #[error("The folder cannot be created: {0}")]
    Pin(#[source] std::io::Error),
}

impl ClosureError {
    #[must_use = "only checks the variant"]
    pub const fn log_level(&self) -> log::Level {
        if let Self::Run(error) = self {
            error.log_level()
        } else {
            log::Level::Warn
        }
    }
}
