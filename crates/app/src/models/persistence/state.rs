use drakeflake_file::{LIST_TYPE, list_input, listed};
use drakeflake_flake::{
    NewPlace, PersistKind, PersistScope, PersistedRow, Persistence, PlaceIn, RowState,
};
use drakeflake_scan::{EntryKind, Kept};
use drakeflake_state::ManagedState;
use serde::de::value::{Error as ValueError, StrDeserializer};
use serde::{Deserialize as _, Serialize};
use serde_json::{Value, json};

use super::error::PersistError;
use super::{Load, PersistenceModel, PersistenceMsg, Shown, tree};

#[derive(Serialize)]
#[serde(untagged)]
enum ListEdit<'a> {
    Staged {
        name: &'a str,
        #[serde(rename = "type")]
        type_name: &'static str,
        input: String,
    },
    Refused {
        error: String,
    },
}

impl PersistenceModel {
    pub(super) fn handle(&mut self, message: PersistenceMsg) {
        match message {
            PersistenceMsg::Reset => {
                self.load = Load::Idle;
                self.error.clear();
                self.data = None;
                self.storage.clear();
                self.expanded.clear();
            }
            PersistenceMsg::Loaded(result) => {
                self.load = Load::Done;

                match result {
                    Ok(data) => {
                        self.error.clear();
                        self.data = data;
                    }
                    Err(error) => {
                        self.error = error.to_string();
                        self.data = None;
                    }
                }

                let storages = self
                    .data
                    .as_ref()
                    .map(|data| data.storages.as_slice())
                    .unwrap_or_default();

                if !storages.contains(&self.storage) {
                    self.storage = storages.first().cloned().unwrap_or_default();
                }
            }
            PersistenceMsg::Changes { saved, plan } => {
                self.saved = *saved;
                self.plan = *plan;
            }
            PersistenceMsg::Scanned(result) => {
                self.scanning = false;

                match result {
                    Ok(scan) => {
                        self.scan_error.clear();
                        self.scan = Some(scan);
                    }
                    Err(error) => self.scan_error = error.to_string(),
                }
            }
        }
    }

    pub(super) fn rebuild(&mut self) {
        self.rows = self
            .data
            .as_ref()
            .map(|data| persisted_rows(data, &self.saved, &self.plan))
            .unwrap_or_default();

        let base = self.base_path().map(str::to_owned);
        let kept: Kept<'_> = self
            .rows
            .iter()
            .filter(|row| row.state != RowState::Remove)
            .map(|row| (row.path.as_str(), entry_kind(row.kind)))
            .collect();

        let filtered = self
            .scan
            .as_ref()
            .zip(base.as_deref())
            .and_then(|(scan, at)| {
                let node = tree::find(&scan.tree, at)?;
                Some((drakeflake_scan::without_kept(node, at, &kept)?, at))
            });

        self.ephemeral_size = filtered.as_ref().map_or(0, |(node, _)| node.size);
        self.ephemeral_files = filtered.as_ref().map_or(0, |(node, _)| node.files);
        self.ephemeral_hidden = filtered.as_ref().map_or(0, |(node, _)| node.hidden);
        self.ephemeral = filtered
            .map(|(node, at)| tree::rows(&node, at, &self.expanded))
            .unwrap_or_default();
        self.state_changed();
    }

    pub(super) fn base_path(&self) -> Option<&str> {
        match self.scope {
            Shown::System => Some("/"),
            Shown::Home => self
                .data
                .as_ref()?
                .homes
                .get(self.user.as_ref()?)
                .map(String::as_str),
        }
    }

    pub(super) fn in_scope(&self, row: &PersistedRow) -> bool {
        match (self.scope, row.scope) {
            (Shown::System, PersistScope::System) => true,
            (Shown::Home, PersistScope::User | PersistScope::Home) => {
                self.user.as_deref() == Some(row.user.as_str())
            }
            (Shown::System, PersistScope::User | PersistScope::Home)
            | (Shown::Home, PersistScope::System) => false,
        }
    }

    pub(super) fn place_for(
        &self,
        path: &str,
        kind: PersistKind,
    ) -> Result<NewPlace, PersistError> {
        let data = self.data.as_ref().ok_or(PersistError::NotLoaded)?;

        let place_in = match self.scope {
            Shown::System => PlaceIn::System,
            Shown::Home => {
                let user = self.user.as_deref().ok_or(PersistError::NoUser)?;
                let folder = self
                    .base_path()
                    .ok_or_else(|| PersistError::UnknownHome(user.to_owned()))?;

                PlaceIn::Home { user, folder }
            }
        };

        data.new_place(place_in, &self.storage, path, kind)
            .map_err(PersistError::Place)
    }

    pub(super) fn edit(&self, option: &str, change: impl FnOnce(&mut Vec<String>)) -> Value {
        let Some(mut entries) = listed(&self.plan, option) else {
            return json!(ListEdit::Refused {
                error: format!(
                    "{option} is set in a form this page cannot change. Edit it on the Options page."
                ),
            });
        };

        change(&mut entries);
        json!(ListEdit::Staged {
            name: option,
            type_name: LIST_TYPE,
            input: list_input(&entries),
        })
    }
}

pub(super) fn persisted_rows(
    data: &Persistence,
    saved: &ManagedState,
    plan: &ManagedState,
) -> Vec<PersistedRow> {
    drakeflake_flake::persisted_rows(
        data,
        |option| listed(saved, option),
        |option| listed(plan, option),
    )
}

const fn entry_kind(kind: PersistKind) -> EntryKind {
    match kind {
        PersistKind::Dir => EntryKind::Dir,
        PersistKind::File => EntryKind::File,
    }
}

pub(super) fn persist_kind(kind: &str) -> Result<PersistKind, PersistError> {
    let scanned =
        EntryKind::deserialize(StrDeserializer::<ValueError>::new(kind)).map_err(|err| {
            PersistError::UnknownKind {
                kind: kind.to_owned(),
                reason: err.to_string(),
            }
        })?;

    Ok(match scanned {
        EntryKind::Dir => PersistKind::Dir,
        EntryKind::File | EntryKind::Link | EntryKind::Other => PersistKind::File,
    })
}

pub(super) fn push_absent(entries: &mut Vec<String>, entry: String) {
    if !entries.contains(&entry) {
        entries.push(entry);
    }
}
