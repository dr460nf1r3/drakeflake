use core::fmt;

use drakeflake_flake::FlakeError;
use drakeflake_fleet::{FleetError, MINIMUM};

/// Why the Fleet page shows no node list. Each one keeps colmena away from the hive.
#[derive(Debug)]
pub enum FleetProblem {
    /// `colmenaHive` exists but does not evaluate.
    Hive(FlakeError),
    /// colmena runs in the flake's folder, which a remote flake does not have.
    NotLocal,
    Missing,
    /// The tray knows the target of a hive only after the app read it once.
    NotRead,
    /// Older than [`MINIMUM`], or a version that cannot be read. Holds what was found.
    Outdated(String),
    Colmena(FleetError),
    /// `colmena_source = flake_input` and the input does not build.
    InputBuild(FlakeError),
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

impl fmt::Display for FleetProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hive(error) => write!(f, "The colmenaHive output does not evaluate: {error}"),
            Self::NotLocal => f.write_str(
                "colmena needs the flake in a local folder. Load the flake from a folder to see its fleet.",
            ),
            Self::Missing => f.write_str(
                "colmena is not installed. Add pkgs.colmena to your packages, or set DRAKEFLAKE_COLMENA to its path.",
            ),
            Self::NotRead => f.write_str(
                "The tray checks this hive after DrakeFlake has read it once. Open the flake on the Fleet page.",
            ),
            Self::Outdated(found) => {
                write!(f, "DrakeFlake needs colmena {MINIMUM} or newer, found {found}.")
            }
            Self::Colmena(error) => error.fmt(f),
            Self::InputBuild(error) => write!(
                f,
                "The colmena input of the flake does not build: {error} In Settings → Integrations, set colmena to the one in PATH to use the colmena you installed."
            ),
        }
    }
}

impl core::error::Error for FleetProblem {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Hive(error) | Self::InputBuild(error) => Some(error),
            Self::Colmena(error) => Some(error),
            Self::NotLocal | Self::Missing | Self::NotRead | Self::Outdated(_) => None,
        }
    }
}
