//! Whether the commits a node is missing change it.

use serde::{Deserialize, Serialize};

use crate::status::NodeStatus;

/// A revision this short could match many commits.
const MIN_COMMIT_CHARS: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Effect {
    /// Both commits build the same system, apart from the recorded commit.
    Same,
    Differs,
}

/// The verdict on the commit a node ran when the comparison started.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    pub commit: String,
    pub effect: Effect,
}

impl NodeStatus {
    /// The commit a clean build of the node recorded. The text comes from the node and reaches git
    /// and Nix, so only a hash passes.
    #[must_use = "only reads the status"]
    pub fn commit(&self) -> Option<&str> {
        self.revision.as_deref().filter(|revision| {
            revision.len() >= MIN_COMMIT_CHARS && revision.chars().all(|ch| ch.is_ascii_hexdigit())
        })
    }
}

impl Verdict {
    /// The effect, while the node still runs the commit that was compared.
    #[must_use = "only compares the commits"]
    pub fn effect_on(&self, status: &NodeStatus) -> Option<Effect> {
        (status.commit() == Some(&self.commit)).then_some(self.effect)
    }
}
