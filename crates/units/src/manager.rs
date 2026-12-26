use core::fmt;
use core::str::FromStr;
use core::time::Duration;

use drakeflake_exec::{Captured, Context};

use crate::error::UnitsError;
use crate::name::UnitName;

const TIMEOUT: Duration = Duration::from_secs(10);

/// The systemd that runs a unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Manager {
    System,
    /// The one of the user who runs the app.
    User,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Start,
    Stop,
    Restart,
    Reload,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownAction(String);

impl Manager {
    const fn args(self) -> &'static [&'static str] {
        match self {
            Self::System => &[],
            Self::User => &["--user"],
        }
    }

    pub(crate) fn ask<'a>(
        self,
        exec: &Context,
        args: impl IntoIterator<Item = &'a str>,
    ) -> Result<Captured, UnitsError> {
        let args = self.args().iter().copied().chain(args);
        let captured = exec
            .probe("systemctl", args, TIMEOUT)
            .map_err(UnitsError::Run)?;

        if captured.success() {
            Ok(captured)
        } else {
            Err(UnitsError::of(&captured))
        }
    }
}

impl Action {
    pub const ALL: [Self; 4] = [Self::Start, Self::Stop, Self::Restart, Self::Reload];

    #[must_use = "only names the action"]
    pub const fn verb(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Stop => "stop",
            Self::Restart => "restart",
            Self::Reload => "reload",
        }
    }
}

impl FromStr for Action {
    type Err = UnknownAction;

    fn from_str(verb: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|action| action.verb() == verb)
            .ok_or_else(|| UnknownAction(verb.to_owned()))
    }
}

impl fmt::Display for UnknownAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Unknown action \"{}\" for a unit", self.0)
    }
}

impl core::error::Error for UnknownAction {}

/// The arguments of `systemctl`.
#[must_use = "the argv is only built"]
pub fn action_args(manager: Manager, action: Action, unit: &UnitName) -> Vec<String> {
    manager
        .args()
        .iter()
        .copied()
        .chain([action.verb(), "--", unit.as_str()])
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests;
