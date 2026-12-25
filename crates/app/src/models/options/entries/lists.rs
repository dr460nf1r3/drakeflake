use std::collections::HashMap;

use drakeflake_render::OptionName;
use serde_json::{Value, json};

use crate::hub::EvalError;
use crate::hub::editor::Location;
use crate::hub::entries::{Entry, EntryList};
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
    error: String,
    loading: bool,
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

    /// `None` while the entries of `parent` are already being read.
    pub fn begin(&mut self, parent: &OptionName) -> Option<u32> {
        let loaded = self.lists.entry(parent.clone()).or_default();

        (!core::mem::replace(&mut loaded.loading, true)).then_some(self.round)
    }

    pub fn answer(&mut self, parent: OptionName, round: u32, result: Result<EntryList, EvalError>) {
        let loaded = self.lists.entry(parent).or_default();
        loaded.loading = false;
        loaded.round = Some(round);

        match result {
            Ok(list) => {
                loaded.list = list;
                loaded.error.clear();
            }
            Err(error) => loaded.error = error.to_string(),
        }
    }

    pub fn of(&self, parent: &str) -> Option<&EntryList> {
        self.lists.get(parent).map(|loaded| &loaded.list)
    }

    pub fn value(&self, parent: &str) -> Value {
        let Some(loaded) = self.lists.get(parent) else {
            return json!({ "state": ValueState::Unknown, "error": "", "rows": [] });
        };

        let rows: Vec<Value> = loaded.list.entries.iter().map(row).collect();
        json!({ "state": self.state(loaded), "error": loaded.error, "rows": rows })
    }

    fn state(&self, loaded: &Loaded) -> ValueState {
        if loaded.loading {
            ValueState::Loading
        } else if loaded.round != Some(self.round) {
            ValueState::Unknown
        } else if loaded.error.is_empty() {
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
