use drakeflake_flake::FlakeError;
use drakeflake_fleet::{FleetError, MINIMUM};
use thiserror::Error;

/// Why the Fleet page shows no node list. Each one keeps colmena away from the hive.
#[derive(Debug, Error)]
pub enum FleetProblem {
    /// `colmenaHive` exists but does not evaluate.
    #[error("The colmenaHive output does not evaluate: {0}")]
    Hive(#[source] FlakeError),
    /// colmena runs in the flake's folder, which a remote flake does not have.
    #[error(
        "colmena needs the flake in a local folder. Load the flake from a folder to see its fleet."
    )]
    NotLocal,
    #[error(
        "colmena is not installed. Add pkgs.colmena to your packages, or set DRAKEFLAKE_COLMENA to its path."
    )]
    Missing,
    /// The tray knows the target of a hive only after the app read it once.
    #[error(
        "The tray checks this hive after DrakeFlake has read it once. Open the flake on the Fleet page."
    )]
    NotRead,
    /// Older than [`MINIMUM`], or a version that cannot be read. Holds what was found.
    #[error("DrakeFlake needs colmena {MINIMUM} or newer, found {0}.")]
    Outdated(String),
    #[error("{0}")]
    Colmena(#[source] FleetError),
    /// `colmena_source = flake_input` and the input does not build.
    #[error(
        "The colmena input of the flake does not build: {0} In Settings → Integrations, set colmena to the one in PATH to use the colmena you installed."
    )]
    InputBuild(#[source] FlakeError),
}

impl FleetProblem {
    #[must_use = "only inspects the problem"]
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::Hive(error) | Self::InputBuild(error) => error.is_cancelled(),
            Self::Colmena(error) => error.is_cancelled(),
            Self::NotLocal | Self::Missing | Self::NotRead | Self::Outdated(_) => false,
        }
    }

    /// The banner QML shows.
    #[must_use = "only names the problem"]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Hive(_) => "hive",
            Self::NotLocal => "not_local",
            Self::Missing => "missing",
            Self::NotRead => "not_read",
            Self::Outdated(_) => "outdated",
            Self::Colmena(_) => "colmena",
            Self::InputBuild(_) => "input_build",
        }
    }
}
