use std::collections::HashMap;

use drakeflake_render::OptionName;
use serde_json::{Value, json};

use crate::hub::editor::Location;
use crate::hub::entries::{Entry, EntryList};
use crate::hub::{EvalError, Reply, Request, Ticket};
use crate::models::value_state::ValueState;

#[derive(Default)]
pub struct EntryLists {
    lists: HashMap<OptionName, Loaded>,
    /// Goes up with each new evaluation of the configuration.
    round: u32,
}

#[derive(Default)]
struct Loaded {
    list: EntryList,
    /// For the round it was asked in.
    request: Request<u32>,
    round: Option<u32>,
}

impl EntryLists {
    pub fn reset(&mut self) {
        self.lists.clear();
        self.next_round();
    }

    /// The old lists stay until the new ones are there.
    pub const fn next_round(&mut self) {
        self.round = self.round.wrapping_add(1);
    }

    pub fn is_loading(&self, parent: &str) -> bool {
        self.lists
            .get(parent)
            .is_some_and(|loaded| loaded.request.is_running())
    }

    pub fn ask(&mut self, parent: OptionName, ticket: Ticket) {
        let loaded = self.lists.entry(parent).or_default();
        loaded.request.ask(self.round, ticket);
    }

    pub fn answer(&mut self, parent: &str, reply: Reply<EntryList, EvalError>) {
        let Some(loaded) = self.lists.get_mut(parent) else {
            return;
        };

        let Some((round, result)) = loaded.request.settle(reply) else {
            return;
        };

        loaded.round = Some(round);

        match result {
            Ok(list) => loaded.list = list,
            Err(error) => loaded.request.fail(round, &error),
        }
    }

    #[cfg(test)]
    pub fn pretend(
        &mut self,
        parent: &str,
        result: Result<EntryList, crate::hub::Unanswered<EvalError>>,
    ) -> Reply<EntryList, EvalError> {
        let loaded = self.lists.entry(parent.into()).or_default();
        loaded.request.pretend(self.round, result)
    }

    pub fn of(&self, parent: &str) -> Option<&EntryList> {
        self.lists.get(parent).map(|loaded| &loaded.list)
    }

    pub fn value(&self, parent: &str) -> Value {
        let Some(loaded) = self.lists.get(parent) else {
            return json!({ "state": ValueState::Unknown, "error": "", "rows": [] });
        };

        let rows: Vec<Value> = loaded.list.entries.iter().map(row).collect();
        json!({ "state": self.state(loaded), "error": loaded.request.error(), "rows": rows })
    }

    fn state(&self, loaded: &Loaded) -> ValueState {
        if loaded.request.is_running() {
            ValueState::Loading
        } else if loaded.round != Some(self.round) {
            ValueState::Unknown
        } else if loaded.request.failed().is_none() {
            ValueState::Ready
        } else {
            ValueState::Error
        }
    }
}

fn row(entry: &Entry) -> Value {
    let locations: Vec<&Location> = entry
        .definitions
        .iter()
        .map(|definition| &definition.location)
        .collect();

    json!({ "option": entry.option, "label": entry.label, "locations": locations })
}
