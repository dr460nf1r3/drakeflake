//! Whether a node is fine after a deploy, compared with what it ran before.

use drakeflake_units::UnitName;

use crate::checks::StorePath;
use crate::status::{NodeStatus, Reach};

/// `systemctl is-system-running` while the node still boots or activates.
const STARTING: &str = "starting";
pub const WORSE_STATES: [&str; 2] = ["degraded", "maintenance"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unhealthy {
    Offline,
    /// The node answered but the status script printed nothing usable.
    CheckFailed,
    /// The running system is not the one the deploy built. Holds what runs.
    OtherSystem(Option<StorePath>),
    /// `running` before the deploy, this state after it.
    StateWorse(String),
    NewFailedUnits(Vec<UnitName>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Health {
    Healthy,
    /// Offline or still starting. The check asks again until the health timeout ends.
    Pending(Unhealthy),
    Unhealthy(Vec<Unhealthy>),
}

impl Unhealthy {
    #[must_use = "only names the reason"]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::CheckFailed => "check_failed",
            Self::OtherSystem(_) => "other_system",
            Self::StateWorse(_) => "state_worse",
            Self::NewFailedUnits(_) => "new_failed_units",
        }
    }
}

impl Health {
    /// What a node that is still pending when the timeout ends counts as.
    #[must_use = "the final health is only computed"]
    pub fn settle(self) -> Self {
        match self {
            Self::Pending(reason) => Self::Unhealthy(vec![reason]),
            Self::Healthy | Self::Unhealthy(_) => self,
        }
    }

    #[must_use = "only inspects the health"]
    pub const fn is_pending(&self) -> bool {
        matches!(self, Self::Pending(_))
    }
}

/// The rules of the health check. `before` is the status taken before the deploy, `built` the
/// system the deploy built for this node. Without `before`, a degraded node and every failed unit count.
#[must_use = "the health is only computed"]
pub fn health(before: Option<&NodeStatus>, after: &Reach, built: Option<&StorePath>) -> Health {
    let status = match after {
        Reach::Online(status) => status,
        Reach::Offline(_) => return Health::Pending(Unhealthy::Offline),
        Reach::Failed(..) => return Health::Pending(Unhealthy::CheckFailed),
    };

    let state = status.state.as_deref();

    if state == Some(STARTING) {
        return Health::Pending(Unhealthy::StateWorse(STARTING.to_owned()));
    }

    let mut reasons = Vec::new();

    if let Some(built) = built
        && status.current.as_ref() != Some(built)
    {
        reasons.push(Unhealthy::OtherSystem(status.current.clone()));
    }

    let was_running = before.is_none_or(|before| before.state.as_deref() == Some("running"));

    if let Some(state) = state
        && was_running
        && WORSE_STATES.contains(&state)
    {
        reasons.push(Unhealthy::StateWorse(state.to_owned()));
    }

    let new_units: Vec<UnitName> = status
        .failed_units
        .iter()
        .filter(|unit| before.is_none_or(|before| !before.failed_units.contains(unit)))
        .cloned()
        .collect();

    if !new_units.is_empty() {
        reasons.push(Unhealthy::NewFailedUnits(new_units));
    }

    if reasons.is_empty() {
        Health::Healthy
    } else {
        Health::Unhealthy(reasons)
    }
}

#[cfg(test)]
mod tests;
