use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{PersistKind, PersistPlace, PersistScope, Persistence};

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

/// `saved` and `plan` list the entries of one option in the managed file, `None` when it is not a plain list.
pub fn persisted_rows(
    data: &Persistence,
    saved: impl Fn(&str) -> Option<Vec<String>>,
    plan: impl Fn(&str) -> Option<Vec<String>>,
) -> Vec<PersistedRow> {
    let mut rows = evaluated_rows(data, &saved, &plan);
    let mut seen: BTreeSet<(String, String)> = rows
        .iter()
        .map(|row| (row.option.clone(), row.entry.clone()))
        .collect();

    rows.extend(staged_rows(data, &saved, &plan, &mut seen));
    rows.sort_by(|one, other| one.path.cmp(&other.path));
    rows
}

fn evaluated_rows(
    data: &Persistence,
    saved: &impl Fn(&str) -> Option<Vec<String>>,
    plan: &impl Fn(&str) -> Option<Vec<String>>,
) -> Vec<PersistedRow> {
    data.entries
        .iter()
        .map(|entry| {
            let option = PersistPlace::of(entry).option();
            let holds = |listed: &dyn Fn(&str) -> Option<Vec<String>>| {
                listed(&option).is_some_and(|list| list.contains(&entry.entry))
            };

            let in_saved = holds(saved);
            let state = if in_saved && !holds(plan) {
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
    saved: &impl Fn(&str) -> Option<Vec<String>>,
    plan: &impl Fn(&str) -> Option<Vec<String>>,
    seen: &mut BTreeSet<(String, String)>,
) -> Vec<PersistedRow> {
    let mut rows = Vec::new();

    for place in data.places() {
        let option = place.option();
        let saved_list = saved(&option).unwrap_or_default();

        for entry in plan(&option).unwrap_or_default() {
            if !seen.insert((option.clone(), entry.clone())) {
                continue;
            }

            rows.push(PersistedRow {
                path: data.absolute(&place, &entry),
                state: if saved_list.contains(&entry) {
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
                entry,
            });
        }
    }

    rows
}
