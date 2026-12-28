use drakeflake_exec::ExecError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FleetError {
    #[error("{0}")]
    Run(#[source] ExecError),
    /// `colmena --version` printed something that is not a version.
    #[error("Cannot read the colmena version from “{0}”. DrakeFlake needs colmena 0.6.0 or newer.")]
    UnknownVersion(String),
    /// The hive was made by a colmena with another schema. Holds Nix's own line.
    #[error(
        "{0} In Settings → Integrations, set colmena to the flake input, or run a colmena of the version that the hive's makeHive comes from."
    )]
    SchemaMismatch(String),
    /// colmena's `Failed to load the hive` message.
    #[error("colmena cannot load the hive: {0}")]
    LoadFailed(String),
    /// Any other failure, with the last lines colmena printed.
    #[error("colmena failed:\n{0}")]
    Failed(String),
    #[error("colmena printed an unreadable node list: {0}")]
    BadOutput(#[source] serde_json::Error),
}

impl FleetError {
    #[must_use = "only inspects the error"]
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::Run(error) => error.is_cancelled(),
            Self::UnknownVersion(_)
            | Self::SchemaMismatch(_)
            | Self::LoadFailed(_)
            | Self::Failed(_)
            | Self::BadOutput(_) => false,
        }
    }

    #[must_use = "only inspects the error"]
    pub const fn is_timeout(&self) -> bool {
        matches!(self, Self::Run(error) if error.is_timeout())
    }
}
