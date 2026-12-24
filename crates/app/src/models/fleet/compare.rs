use drakeflake_fleet::{Effect, Expected, InSync, Node, NodeStatus, Reach};
use serde_json::{Map, Value, json};

use super::status::revision_match;
use super::{Checked, FleetModel, Phase};
use crate::hub::fleet::{CompareRequest, Compared, FleetSystems, Origin};

/// Whether the user asked for a comparison since the flake loaded. Systems read from the cache do
/// not count, so a deploy compares again only after the user did.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    #[default]
    No,
    Yes,
}

impl FleetModel {
    pub(super) fn take_systems(&mut self, found: FleetSystems) {
        let token = match found.origin {
            Origin::User => self.comparing.take(),
            Origin::Cache => None,
        };

        // The cancel can come after the evaluation ended and before this message.
        if token.is_some_and(|token| token.is_cancelled()) {
            return;
        }

        match found.compared {
            Compared::Done(systems) => {
                self.expected = systems;
                self.verdicts = found.verdicts;
                self.compare_message.clear();
            }
            Compared::Failed(problem) => self.compare_message = problem.to_string(),
            Compared::Cancelled => {}
        }
    }

    /// Returns why nothing started, or an empty text. A running comparison is no reason.
    pub(super) fn start_compare(&mut self) -> String {
        if self.phase != Phase::Ready || self.comparing.is_some() {
            return String::new();
        }

        let names = self.nodes.iter().map(|node| node.name.clone()).collect();

        let commits = self
            .nodes
            .iter()
            .filter_map(|node| {
                let commit = self.online(node)?.commit()?;
                let flake = self.flake.commit.as_deref();

                (revision_match(Some(commit), flake) == "differs")
                    .then(|| (node.name.clone(), commit.to_owned()))
            })
            .collect();

        match self.hub.compare_fleet(CompareRequest { names, commits }) {
            Ok(token) => {
                self.comparing = Some(token);
                self.asked = Asked::Yes;
                self.compare_message.clear();
                self.state_changed();
                String::new()
            }
            Err(error) => error.to_string(),
        }
    }

    /// The deploy calls this when a run ends.
    pub(super) fn compare_after_deploy(&mut self) -> String {
        match self.asked {
            Asked::Yes => self.start_compare(),
            Asked::No => String::new(),
        }
    }

    pub(super) fn out_of_sync(&self, node: &Node) -> bool {
        let reach = self.checked.get(&node.name).map(|checked| &checked.reach);

        self.effect(node) != Some(Effect::Same)
            && self
                .expected
                .get(&node.name)
                .is_some_and(|expected| expected.compare(running(reach)) == InSync::No)
    }

    fn online(&self, node: &Node) -> Option<&NodeStatus> {
        match &self.checked.get(&node.name)?.reach {
            Reach::Online(status) => Some(status),
            Reach::Offline(_) | Reach::Failed(..) => None,
        }
    }

    pub(super) fn effect(&self, node: &Node) -> Option<Effect> {
        self.verdicts.get(&node.name)?.effect_on(self.online(node)?)
    }
}

fn running(reach: Option<&Reach>) -> Option<&drakeflake_fleet::StorePath> {
    match reach {
        Some(Reach::Online(status)) => status.current.as_ref(),
        Some(Reach::Offline(_) | Reach::Failed(..)) | None => None,
    }
}

/// What the row details say about newer commits, or null when git does not know the node's commit.
pub fn pending_json(checked: Option<&Checked>, effect: Option<Effect>) -> Value {
    checked
        .and_then(|checked| checked.pending.as_ref())
        .map_or(Value::Null, |pending| {
            json!({
                "behind": pending.behind,
                "ahead": pending.ahead,
                "commits": pending
                    .commits
                    .iter()
                    .map(|commit| json!({ "commit": commit.short, "subject": commit.subject }))
                    .collect::<Vec<_>>(),
                "effect": match effect {
                    Some(Effect::Same) => "same",
                    Some(Effect::Differs) => "differs",
                    None => "",
                },
            })
        })
}

/// `in_sync` is empty before the first comparison, else `yes`, `no`, `same` (only the recorded
/// commit differs), `unknown` or `not_evaluated`.
pub fn sync_columns(
    expected: Option<&Expected>,
    reach: Option<&Reach>,
    effect: Option<Effect>,
) -> Map<String, Value> {
    let in_sync = expected.map_or("", |expected| match expected.compare(running(reach)) {
        InSync::Yes => "yes",
        InSync::No if effect == Some(Effect::Same) => "same",
        InSync::No => "no",
        InSync::Unknown => "unknown",
        InSync::Broken => "not_evaluated",
    });

    let (path, error) = match expected {
        Some(Expected::System(path)) => (path.as_str(), ""),
        Some(Expected::Broken(error)) => ("", error.as_deref().unwrap_or_default()),
        None => ("", ""),
    };

    let mut columns = Map::new();
    columns.insert("in_sync".into(), json!(in_sync));
    columns.insert("expected".into(), json!(path));
    columns.insert("expected_error".into(), json!(error));
    columns
}

#[cfg(test)]
mod tests;
