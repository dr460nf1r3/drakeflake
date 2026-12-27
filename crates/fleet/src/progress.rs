//! Where each node of a `colmena apply --verbose` run is, read from its plain output lines.

use std::collections::{BTreeMap, BTreeSet};

use crate::checks::{NodeName, StorePath};
use crate::deploy::Goal;
use crate::status::{clean, labelled};
use crate::units::UnitChanges;

/// How every line starts that lists what a dry activation would do.
const WOULD: &str = "would ";
const MAX_WOULD_LINES: usize = 64;
/// colmena's label for a job that covers several nodes, as an evaluation chunk does.
const CHUNK_LABEL: &str = "(...)";
const EVALUATING: &str = "Evaluating ";
const EVALUATION_FAILED: &str = "Evaluation failed: ";
const BUILT: &str = "Built \"";
const BUILT_ON_NODE: &str = "\" on target node";
const PUSHED: &str = "Pushed system closure";
const PUSHING: [&str; 2] = ["Pushing system closure", PUSHED];
const KEYS: [&str; 4] = [
    "Uploading keys",
    "Uploading pre-activation keys...",
    "Uploaded keys (pre-activation)",
    "No pre-activation keys to upload",
];
const ACTIVATING: [&str; 3] = [
    "Activating system profile",
    "Checking remote profile...",
    "Remote profile known",
];
const REBOOTED: &str = "Rebooted";
const REBOOTING: [&str; 3] = ["Rebooting", "Waiting for reboot", REBOOTED];
const DONE: [&str; 5] = [
    "Activation successful",
    "Activation successful (test)",
    "Will be activated next boot",
    "Dry activation successful",
    "Uploaded keys",
];
const ACTIVATION_FAILED: &str = "Activation failed: ";
const FAILED: [&str; 7] = [
    EVALUATION_FAILED,
    "Build failed: ",
    "Push failed: ",
    "Key upload failed: ",
    ACTIVATION_FAILED,
    "Reboot failed: ",
    "Failed: ",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeProgress {
    Waiting,
    Evaluating,
    Building,
    Pushing,
    Keys,
    Activating,
    Rebooting,
    Done,
    /// colmena's failure line for the node, without its prefix.
    Failed(Option<String>),
    /// The run ended before this node was done or failed, as after a cancel.
    Stopped,
    /// The node belongs to a later `colmena apply` of the deploy, which never started.
    NotStarted(Skipped),
}

/// Why a later run of a deploy did not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skipped {
    EarlierRunFailed,
    /// A node of the wave before is not healthy.
    UnhealthyWave,
    /// The system is on the node, but another node failed before the safety timer started.
    NotActivated,
    Cancelled,
}

/// How the run ended. Only the exit code says whether the deploy succeeded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunEnd {
    Succeeded,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    nodes: BTreeMap<String, NodeProgress>,
    /// The system colmena built for each node, from its `Built "<path>"` line.
    built: BTreeMap<String, StorePath>,
    /// What a dry activation of each node would do, as the node printed it.
    would: BTreeMap<String, Vec<String>>,
    /// Nodes that colmena reboots after their activation, so the activation is not their end.
    rebooting: BTreeSet<String>,
    activated: BTreeSet<String>,
    ends_with: LastStep,
}

/// The step after which colmena says nothing more about a node that succeeded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LastStep {
    Build,
    Push,
    /// The activation, or the key upload of a keys-only run. Both print a line of their own.
    Reported,
}

impl From<Goal> for LastStep {
    fn from(goal: Goal) -> Self {
        match goal {
            Goal::Build => Self::Build,
            Goal::Push => Self::Push,
            Goal::Switch | Goal::Boot | Goal::Test | Goal::DryActivate | Goal::UploadKeys => {
                Self::Reported
            }
        }
    }
}

impl LastStep {
    /// A node that builds its own system has nothing to push, so its build is the end of a push.
    fn is_done(self, text: &str) -> bool {
        match self {
            Self::Build => text.starts_with(BUILT),
            Self::Push => {
                text == PUSHED || (text.starts_with(BUILT) && text.ends_with(BUILT_ON_NODE))
            }
            Self::Reported => false,
        }
    }
}

impl NodeProgress {
    #[must_use = "only names the state"]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Evaluating => "evaluating",
            Self::Building => "building",
            Self::Pushing => "pushing",
            Self::Keys => "keys",
            Self::Activating => "activating",
            Self::Rebooting => "rebooting",
            Self::Done => "done",
            Self::Failed(_) => "failed",
            Self::Stopped => "stopped",
            Self::NotStarted(_) => "not_started",
        }
    }

    const fn is_final(&self) -> bool {
        matches!(
            self,
            Self::Done | Self::Failed(_) | Self::Stopped | Self::NotStarted(_)
        )
    }

    /// A failed key upload may follow `Done`. Log text can read like a failure, so a later state
    /// of the node itself proves that its job went on.
    const fn gives_way_to(&self, next: &Self) -> bool {
        match self {
            Self::Done => matches!(next, Self::Failed(_)),
            Self::Failed(_) => !matches!(next, Self::Failed(_)),
            Self::Stopped | Self::NotStarted(_) => false,
            Self::Waiting
            | Self::Evaluating
            | Self::Building
            | Self::Pushing
            | Self::Keys
            | Self::Activating
            | Self::Rebooting => true,
        }
    }

    /// Build logs and activation output print with the node's label too, so only exact texts count.
    fn from_text(node: &str, text: &str) -> Option<Self> {
        if let Some(message) = FAILED.iter().find_map(|prefix| text.strip_prefix(prefix)) {
            return Some(Self::Failed(clean(message)));
        }

        let is = |texts: &[&str]| texts.contains(&text);

        if text.strip_prefix("Building ") == Some(node) || text.starts_with(BUILT) {
            Some(Self::Building)
        } else if is(&PUSHING) {
            Some(Self::Pushing)
        } else if is(&KEYS) {
            Some(Self::Keys)
        } else if is(&ACTIVATING) {
            Some(Self::Activating)
        } else if is(&REBOOTING) {
            Some(Self::Rebooting)
        } else if is(&DONE) {
            Some(Self::Done)
        } else {
            None
        }
    }
}

impl Progress {
    #[must_use = "the progress is only built"]
    pub fn new(nodes: &[NodeName]) -> Self {
        Self {
            nodes: nodes
                .iter()
                .map(|name| (name.as_str().to_owned(), NodeProgress::Waiting))
                .collect(),
            built: BTreeMap::new(),
            would: BTreeMap::new(),
            rebooting: BTreeSet::new(),
            activated: BTreeSet::new(),
            ends_with: LastStep::Reported,
        }
    }

    /// Every node of this run reboots after its activation, so it is done only once `Rebooted`.
    #[must_use = "the progress is only built"]
    pub fn with_reboot(mut self) -> Self {
        self.rebooting = self.nodes.keys().cloned().collect();
        self
    }

    /// A build or a push ends without a line of its own, so the goal says which line is the last.
    #[must_use = "the progress is only built"]
    pub fn with_goal(mut self, goal: Goal) -> Self {
        self.ends_with = goal.into();
        self
    }

    #[must_use = "only reads the progress"]
    pub const fn built(&self) -> &BTreeMap<String, StorePath> {
        &self.built
    }

    /// The unit changes of every node that a dry activation reached to its end.
    #[must_use = "only reads the progress"]
    pub fn units(&self) -> BTreeMap<String, UnitChanges> {
        self.nodes
            .iter()
            .filter(|(_, state)| **state == NodeProgress::Done)
            .map(|(name, _)| {
                let lines = self.would.get(name).into_iter().flatten();
                (
                    name.clone(),
                    UnitChanges::from_lines(lines.map(String::as_str)),
                )
            })
            .collect()
    }

    #[must_use = "only reads the progress"]
    pub const fn nodes(&self) -> &BTreeMap<String, NodeProgress> {
        &self.nodes
    }

    /// The nodes whose job ended before the activation, so they still run what they ran before.
    pub fn never_activated(&self) -> impl Iterator<Item = &str> {
        self.nodes
            .iter()
            .filter(|(name, state)| {
                **state != NodeProgress::Done && !self.activated.contains(*name)
            })
            .map(|(name, _)| name.as_str())
    }

    /// Reads one output line. Returns whether a node changed its state.
    pub fn observe(&mut self, line: &str) -> bool {
        let Some((label, text)) = labelled(line) else {
            return false;
        };

        // Evaluation runs per chunk, so every node that waits is evaluated from now on.
        if (label == CHUNK_LABEL || self.nodes.contains_key(label)) && text.starts_with(EVALUATING)
        {
            return self.move_all(&NodeProgress::Waiting, &NodeProgress::Evaluating);
        }

        if label == CHUNK_LABEL {
            return text.strip_prefix(EVALUATION_FAILED).is_some_and(|message| {
                self.move_all(
                    &NodeProgress::Evaluating,
                    &NodeProgress::Failed(clean(message)),
                )
            });
        }

        let Some(state) = self.nodes.get_mut(label) else {
            return false;
        };

        if let Some(path) = built_path(text) {
            self.built.insert(label.to_owned(), path);
        }

        if ACTIVATING.contains(&text) || text.starts_with(ACTIVATION_FAILED) {
            self.activated.insert(label.to_owned());
        }

        if text.starts_with(WOULD) {
            let lines = self.would.entry(label.to_owned()).or_default();

            if lines.len() < MAX_WOULD_LINES {
                lines.push(text.to_owned());
            }
        }

        let next = if self.ends_with.is_done(text) {
            Some(NodeProgress::Done)
        } else {
            NodeProgress::from_text(label, text)
        };

        let next = if self.rebooting.contains(label) {
            match next {
                Some(NodeProgress::Done) => None,
                Some(NodeProgress::Rebooting) if text == REBOOTED => Some(NodeProgress::Done),
                other => other,
            }
        } else {
            next
        };

        match next {
            Some(next) if state.gives_way_to(&next) && *state != next => {
                *state = next;
                true
            }
            Some(_) | None => false,
        }
    }

    /// The exit code decides: a run that succeeded deployed every node, whatever the text said.
    pub fn finish(&mut self, end: RunEnd) {
        for state in self.nodes.values_mut() {
            match end {
                RunEnd::Succeeded => *state = NodeProgress::Done,
                RunEnd::Failed | RunEnd::Cancelled if !state.is_final() => {
                    *state = NodeProgress::Stopped;
                }
                RunEnd::Failed | RunEnd::Cancelled => {}
            }
        }
    }

    fn move_all(&mut self, from: &NodeProgress, to: &NodeProgress) -> bool {
        let mut moved = false;

        for state in self.nodes.values_mut().filter(|state| *state == from) {
            state.clone_from(to);
            moved = true;
        }

        moved
    }
}

/// `Built "<path>"` or `Built "<path>" on target node`. Anything else in the quotes is refused.
fn built_path(text: &str) -> Option<StorePath> {
    let (path, _) = text.strip_prefix(BUILT)?.split_once('"')?;
    path.parse().ok()
}

#[cfg(test)]
mod tests;
