use std::collections::BTreeMap;

use drakeflake_edit::dotted;
use drakeflake_render::split_option_name;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use super::OwnFiles;
use crate::hub::ownfiles::{EntryPlace, EntryRequest, OwnEntry, Request};
use crate::models::changes::risk_of;

/// By the page that asked, so a list and the form above it do not replace each other.
#[derive(Default)]
pub struct OwnEntries(BTreeMap<String, Vec<EntryPlace>>);

impl OwnEntries {
    pub fn put(&mut self, key: String, places: Vec<EntryPlace>) {
        self.0.insert(key, places);
    }

    pub fn view(&self) -> Value {
        let page = |(key, places): (&String, &Vec<EntryPlace>)| {
            let entries: Map<_, _> = places
                .iter()
                .map(|place| (place.entry.to_string(), row(place)))
                .collect();

            (key.clone(), Value::Object(entries))
        };

        Value::Object(self.0.iter().map(page).collect())
    }
}

impl OwnFiles {
    pub fn look_at_entries(&self, key: String, entries: Value) {
        if let Some(entries) = read(entries) {
            self.hub.look_at_own_entries(key, entries);
        }
    }

    pub fn plan_entry(&mut self, action: &str, entry: Value) {
        let Some(entry) = read::<OwnEntry>(entry) else {
            return;
        };

        match action {
            "set" => self.request(Request::Entry(EntryRequest::Set(entry))),
            "remove" => self.request(Request::Entry(EntryRequest::Remove(entry))),
            other => log::warn!("no change of an entry is called {other}"),
        }
    }
}

fn read<T>(value: Value) -> Option<T>
where
    T: DeserializeOwned,
{
    serde_json::from_value(value)
        .inspect_err(|error| log::warn!("cannot read the entry: {error}"))
        .ok()
}

fn row(place: &EntryPlace) -> Value {
    let mut parts = split_option_name(place.entry.as_str());
    let label = parts.pop().unwrap_or_default();

    let files: Vec<Value> = place
        .files
        .iter()
        .map(|file| {
            json!({
                "path": file.path.to_string_lossy(),
                "name": file.name,
                "refusal": file.refusal.as_ref().map_or_else(String::new, ToString::to_string),
            })
        })
        .collect();

    let fields: Map<String, Value> = place
        .fields
        .iter()
        .map(|(name, field)| {
            let (input, refusal) = match &field.input {
                Ok(input) => (input.as_str(), String::new()),
                Err(error) => ("", error.to_string()),
            };

            (
                name.to_string(),
                json!({ "file": field.file, "input": input, "refusal": refusal }),
            )
        })
        .collect();

    json!({
        "files": files,
        "fields": fields,
        "removal": place.removal.as_ref().err().map_or_else(String::new, ToString::to_string),
        "risk": risk_of(&dotted(&parts), &label),
    })
}

#[cfg(test)]
mod tests;
