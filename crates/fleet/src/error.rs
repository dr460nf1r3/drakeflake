use core::fmt;

use drakeflake_exec::ExecError;

#[derive(Debug)]
pub enum FleetError {
    Run(ExecError),
    /// `colmena --version` printed something that is not a version.
    UnknownVersion(String),
    /// The hive was made by a colmena with another schema. Holds Nix's own line.
    SchemaMismatch(String),
    /// colmena's `Failed to load the hive` message.
    LoadFailed(String),
    /// Any other failure, with the last lines colmena printed.
    Failed(String),
    BadOutput(serde_json::Error),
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

impl fmt::Display for FleetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Run(error) => error.fmt(f),
            Self::UnknownVersion(found) => write!(
                f,
                "Cannot read the colmena version from “{found}”. DrakeFlake needs colmena 0.6.0 or newer."
            ),
            Self::SchemaMismatch(line) => write!(
                f,
                "{line} In Settings → Integrations, set colmena to the flake input, or run a colmena of the version that the hive's makeHive comes from."
            ),
            Self::LoadFailed(error) => write!(f, "colmena cannot load the hive: {error}"),
            Self::Failed(tail) => write!(f, "colmena failed:\n{tail}"),
            Self::BadOutput(error) => write!(f, "colmena printed an unreadable node list: {error}"),
        }
    }
}

impl core::error::Error for FleetError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Run(error) => Some(error),
            Self::BadOutput(error) => Some(error),
            Self::UnknownVersion(_)
            | Self::SchemaMismatch(_)
            | Self::LoadFailed(_)
            | Self::Failed(_) => None,
        }
    }
}
