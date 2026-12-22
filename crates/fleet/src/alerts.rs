//! Findings of a fleet check per node. The tray notifies only about new ones.

use std::collections::{BTreeMap, BTreeSet};

use crate::expected::{Expected, InSync};
use crate::health::WORSE_STATES;
use crate::node::Node;
use crate::status::Reach;

/// Ordered by weight, so a node's worst finding comes first in its line.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Alert {
    DoesNotEvaluate,
    Offline,
    /// The node answered, but the status script printed nothing usable.
    CheckFailed,
    /// `systemctl is-system-running` said `degraded` or `maintenance`.
    State(String),
    FailedUnit(String),
    /// The node runs another system than the last comparison with the flake expects.
    OutOfSync,
}

/// What one fleet check saw. `expected` is `None` when no comparison is stored for this flake.
#[derive(Debug, Clone, Copy)]
pub struct Observed<'a> {
    pub nodes: &'a [Node],
    pub reach: &'a BTreeMap<String, Reach>,
    pub expected: Option<&'a BTreeMap<String, Expected>>,
}

/// Findings by node name. A node without findings has no entry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Alerts(BTreeMap<String, BTreeSet<Alert>>);

impl Alert {
    #[must_use = "only formats the finding"]
    fn label(&self) -> String {
        match self {
            Self::DoesNotEvaluate => "does not evaluate".to_owned(),
            Self::Offline => "offline".to_owned(),
            Self::CheckFailed => "status check failed".to_owned(),
            Self::State(state) => state.clone(),
            Self::FailedUnit(unit) => format!("{unit} failed"),
            Self::OutOfSync => "out of sync with the flake".to_owned(),
        }
    }
}

impl Alerts {
    #[must_use = "only collects the findings"]
    pub fn of(observed: Observed<'_>) -> Self {
        let mut found: BTreeMap<String, BTreeSet<Alert>> = BTreeMap::new();

        for node in observed.nodes {
            let mut alerts = BTreeSet::new();
            let expected = observed
                .expected
                .and_then(|systems| systems.get(&node.name));

            if node.broken.is_some() || matches!(expected, Some(Expected::Broken(_))) {
                alerts.insert(Alert::DoesNotEvaluate);
            }

            match observed.reach.get(&node.name) {
                Some(Reach::Online(status)) => {
                    if let Some(state) = status
                        .state
                        .as_deref()
                        .filter(|state| WORSE_STATES.contains(state))
                    {
                        alerts.insert(Alert::State(state.to_owned()));
                    }

                    alerts.extend(
                        status
                            .failed_units
                            .iter()
                            .map(|unit| Alert::FailedUnit(unit.as_str().to_owned())),
                    );

                    if expected.is_some_and(|expected| {
                        expected.compare(status.current.as_ref()) == InSync::No
                    }) {
                        alerts.insert(Alert::OutOfSync);
                    }
                }
                Some(Reach::Offline(_)) => {
                    alerts.insert(Alert::Offline);
                }
                Some(Reach::Failed(..)) => {
                    alerts.insert(Alert::CheckFailed);
                }
                None => {}
            }

            if !alerts.is_empty() {
                found.insert(node.name.clone(), alerts);
            }
        }

        Self(found)
    }

    /// The findings that `before` did not have. A finding that went away and came back counts as
    /// new, since `before` is the check right before this one.
    #[must_use = "only compares the findings"]
    pub fn new_since(&self, before: &Self) -> Self {
        let fresh = self
            .0
            .iter()
            .filter_map(|(node, alerts)| {
                let known = before.0.get(node);
                let new: BTreeSet<Alert> = alerts
                    .iter()
                    .filter(|alert| known.is_none_or(|known| !known.contains(alert)))
                    .cloned()
                    .collect();

                (!new.is_empty()).then(|| (node.clone(), new))
            })
            .collect();

        Self(fresh)
    }

    #[must_use = "only reads the findings"]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Nodes with at least one finding.
    #[must_use = "only counts the nodes"]
    pub fn node_count(&self) -> usize {
        self.0.len()
    }

    /// One line per node, such as `alpha: offline`. Failed units share one part of the line.
    pub fn lines(&self) -> impl Iterator<Item = String> + '_ {
        self.0.iter().map(|(node, alerts)| {
            let units: Vec<&str> = alerts
                .iter()
                .filter_map(|alert| {
                    if let Alert::FailedUnit(unit) = alert {
                        Some(unit.as_str())
                    } else {
                        None
                    }
                })
                .collect();

            let mut parts: Vec<String> = alerts
                .iter()
                .filter(|alert| !matches!(alert, Alert::FailedUnit(_)))
                .map(Alert::label)
                .collect();

            match units.as_slice() {
                [] => {}
                [unit] => parts.push(Alert::FailedUnit((*unit).to_owned()).label()),
                _ => parts.push(format!("failed units {}", units.join(", "))),
            }

            format!("{node}: {}", parts.join(", "))
        })
    }
}

#[cfg(test)]
mod tests;
