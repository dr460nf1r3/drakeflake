//! What the flake would deploy to each node, and whether the node runs it.

use serde::{Deserialize, Serialize};

use crate::checks::StorePath;

/// The result of evaluating one node's `system.build.toplevel`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Expected {
    System(StorePath),
    /// Holds Nix's message when an evaluation of this node alone could read it.
    Broken(Option<String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InSync {
    Yes,
    No,
    /// The flake's system is known, but not what the node runs.
    Unknown,
    /// The node's system does not evaluate, so there is nothing to compare with.
    Broken,
}

impl Expected {
    #[must_use = "only compares the systems"]
    pub fn compare(&self, running: Option<&StorePath>) -> InSync {
        match (self, running) {
            (Self::Broken(_), _) => InSync::Broken,
            (Self::System(expected), Some(running)) if expected == running => InSync::Yes,
            (Self::System(_), Some(_)) => InSync::No,
            (Self::System(_), None) => InSync::Unknown,
        }
    }

    /// A path that fails the store path check counts as a node that does not evaluate.
    #[must_use = "the result is only built"]
    pub fn from_path(path: &str) -> Self {
        path.parse().map_or_else(
            |_refused| Self::Broken(Some(format!("colmena printed no store path: {path}"))),
            Self::System,
        )
    }
}

#[cfg(test)]
mod tests;
