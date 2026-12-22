use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{PersistEntry, PersistKind, PersistPlace, PersistScope, Persistence};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RowState {
    #[serde(rename = "")]
    Kept,
    Add,
    Remove,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PersistedRow {
    pub path: String,
    pub entry: String,
    pub kind: PersistKind,
    pub storage: String,
    pub scope: PersistScope,
    pub user: String,
    pub option: String,
    pub state: RowState,
    pub locked: bool,
    pub source: String,
}

/// The managed lists of one option, read once however many entries and places name it.
struct Listed {
    saved: Vec<String>,
    plan: Vec<String>,
}

/// `saved` and `plan` list the entries of one option in the managed file, `None` when it is not a plain list.
pub fn persisted_rows(
    data: &Persistence,
    saved: impl Fn(&str) -> Option<Vec<String>>,
    plan: impl Fn(&str) -> Option<Vec<String>>,
) -> Vec<PersistedRow> {
    let places = data.places();
    let options: BTreeSet<String> = data
        .entries
        .iter()
        .map(PersistEntry::option)
        .chain(places.iter().map(PersistPlace::option))
        .collect();

    let lists: BTreeMap<String, Listed> = options
        .into_iter()
        .map(|option| {
            let listed = Listed {
                saved: saved(&option).unwrap_or_default(),
                plan: plan(&option).unwrap_or_default(),
            };

            (option, listed)
        })
        .collect();

    let mut rows = evaluated_rows(data, &lists);
    let mut seen: BTreeSet<(String, String)> = rows
        .iter()
        .map(|row| (row.option.clone(), row.entry.clone()))
        .collect();

    rows.extend(staged_rows(data, &places, &lists, &mut seen));
    rows.sort_by(|one, other| one.path.cmp(&other.path));
    rows
}

fn evaluated_rows(data: &Persistence, lists: &BTreeMap<String, Listed>) -> Vec<PersistedRow> {
    data.entries
        .iter()
        .map(|entry| {
            let option = entry.option();
            let (in_saved, in_plan) = lists.get(&option).map_or((false, false), |listed| {
                (
                    listed.saved.contains(&entry.entry),
                    listed.plan.contains(&entry.entry),
                )
            });

            let state = if in_saved && !in_plan {
                RowState::Remove
            } else {
                RowState::Kept
            };

            PersistedRow {
                path: entry.path.clone(),
                entry: entry.entry.clone(),
                kind: entry.kind,
                storage: entry.storage.clone(),
                scope: entry.scope,
                user: entry.user.clone(),
                state,
                locked: !in_saved,
                source: if in_saved {
                    String::new()
                } else {
                    data.source_of(entry).unwrap_or_default()
                },
                option,
            }
        })
        .collect()
}

fn staged_rows(
    data: &Persistence,
    places: &[PersistPlace],
    lists: &BTreeMap<String, Listed>,
    seen: &mut BTreeSet<(String, String)>,
) -> Vec<PersistedRow> {
    let mut rows = Vec::new();

    for place in places {
        let option = place.option();
        let Some(listed) = lists.get(&option) else {
            continue;
        };

        for entry in &listed.plan {
            if !seen.insert((option.clone(), entry.clone())) {
                continue;
            }

            rows.push(PersistedRow {
                path: data.absolute(place, entry),
                state: if listed.saved.contains(entry) {
                    RowState::Kept
                } else {
                    RowState::Add
                },
                kind: place.kind,
                storage: place.storage.clone(),
                scope: place.owner.scope(),
                user: place.owner.user().unwrap_or_default().to_owned(),
                option: option.clone(),
                locked: false,
                source: String::new(),
                entry: entry.clone(),
            });
        }
    }

    rows
}

#[cfg(test)]
mod tests;
