use drakeflake_fleet::{Node, NodeName};
use serde::Deserialize as _;
use serde_json::{Map, Value, json};

use super::deploy::outcome_word;
use super::{FleetModel, Phase};
use crate::hub::fleet::{Chore, ChoreState, ChoreStates, UpkeepRequest};
use crate::hub::{Outcome, fleet};

/// The maintenance that runs, or the one that ran last.
#[derive(Debug, Default)]
pub struct LastUpkeep {
    chore: &'static str,
    running: bool,
    /// Empty while it runs.
    result: &'static str,
    states: ChoreStates,
}

impl LastUpkeep {
    pub(super) const fn is_running(&self) -> bool {
        self.running
    }
}

impl FleetModel {
    /// Returns why nothing started, or an empty text. No name stands for every node here, so an
    /// empty list is refused.
    pub(super) fn start_upkeep(&mut self, names: &Value, name: &str, number: i32) -> String {
        // Rows kept over a reload can name nodes the flake no longer has.
        if self.phase != Phase::Ready {
            return "The hive is being read. Try again once the node list is ready.".to_owned();
        }

        let Some((word, chore)) = chore(name, number) else {
            return format!("There is no maintenance {name} with {number}.");
        };

        let asked = Vec::<String>::deserialize(names).unwrap_or_default();
        let nodes: Vec<NodeName> = self
            .nodes
            .iter()
            .filter(|node| asked.contains(&node.name) && self.deployable(node))
            .filter_map(|node| node.name.parse().ok())
            .collect();

        if nodes.is_empty() {
            return "None of these nodes can be reached from here.".to_owned();
        }

        match fleet::upkeep(&self.hub, UpkeepRequest { nodes, chore }) {
            Ok(()) => {
                self.forget_results();
                self.progress.clear();
                self.upkeep = LastUpkeep {
                    chore: word,
                    running: true,
                    ..LastUpkeep::default()
                };
                self.state_changed();
                String::new()
            }
            Err(error) => error.to_string(),
        }
    }

    pub(super) fn take_upkeep(&mut self, states: ChoreStates) {
        self.upkeep.states = states;
    }

    pub(super) const fn take_upkeep_ended(&mut self, outcome: Outcome) {
        self.upkeep.running = false;
        self.upkeep.result = outcome_word(outcome);
    }

    pub(super) fn upkeep_json(&self) -> Value {
        json!({
            "chore": self.upkeep.chore,
            "running": self.upkeep.running,
            "result": self.upkeep.result,
        })
    }

    pub(super) fn upkeep_columns(&self, node: &Node) -> Map<String, Value> {
        let state = self.upkeep.states.get(&node.name);
        let (word, detail) = match state {
            None => ("", ""),
            Some(ChoreState::Waiting) => ("waiting", ""),
            Some(ChoreState::Running) => ("running", ""),
            Some(ChoreState::ComingBack) => ("coming_back", ""),
            Some(ChoreState::Done(freed)) => ("done", freed.as_deref().unwrap_or_default()),
            Some(ChoreState::Failed(why)) => ("failed", why.as_str()),
            Some(ChoreState::NotStarted) => ("not_started", ""),
            Some(ChoreState::Stopped) => ("stopped", ""),
        };

        let mut columns = Map::new();
        columns.insert("upkeep".into(), json!(word));
        columns.insert("upkeep_chore".into(), json!(self.upkeep.chore));
        columns.insert("upkeep_detail".into(), json!(detail));
        columns
    }
}

fn chore(name: &str, number: i32) -> Option<(&'static str, Chore)> {
    match name {
        "collect" => Some((
            "collect",
            Chore::Collect {
                keep_days: u16::try_from(number).ok().filter(|&days| days > 0)?,
            },
        )),
        "restart" => Some((
            "restart",
            Chore::Restart {
                at_once: usize::try_from(number).ok().filter(|&nodes| nodes > 0)?,
            },
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
