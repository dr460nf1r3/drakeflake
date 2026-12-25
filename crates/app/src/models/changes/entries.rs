use std::collections::{BTreeMap, BTreeSet};

use drakeflake_file::{ChangeKey, OptionState, StagedChanges};
use drakeflake_render::{OptionName, SpecialisationName, render_attr_name, split_option_name};
use drakeflake_state::{ManagedOption, ManagedState};
use serde::Serialize;
use serde_json::{Value, json};

use super::ChangeModel;
use super::json::specialisation;

/// What a removal can break beyond the entry itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(in crate::models) enum Risk {
    #[default]
    None,
    User,
    Mount,
}

#[derive(Default, Serialize)]
struct EntryState {
    option: String,
    label: String,
    managed: bool,
    staged: bool,
    removed: bool,
    risk: Risk,
}

impl ChangeModel {
    pub(super) fn entry_rows(&self, parent: &str) -> Value {
        let above = split_option_name(parent);
        let mut entries: BTreeMap<String, EntryState> = BTreeMap::new();

        for (_, name, state) in self.option_states() {
            let parts = split_option_name(name.as_str());

            let Some(label) = parts
                .strip_prefix(above.as_slice())
                .and_then(|below| below.first())
            else {
                continue;
            };

            let option = format!("{parent}.{}", render_attr_name(label));

            let entry = entries.entry(option.clone()).or_insert_with(|| EntryState {
                option,
                label: label.clone(),
                risk: risk_of(parent, label),
                ..EntryState::default()
            });

            match state {
                OptionState::Set => entry.staged = true,
                OptionState::Reset => entry.removed = true,
                OptionState::Managed => entry.managed = true,
                OptionState::Untouched => {}
            }
        }

        entries.into_values().map(|entry| json!(entry)).collect()
    }

    /// The options of `entry` that the plan sets, with the entry itself.
    pub(super) fn options_of(&self, entry: &str, scope: &str) -> Value {
        let above = split_option_name(entry);
        let scope = specialisation(scope).ok().flatten();

        self.option_states()
            .filter(|(found, name, state)| {
                *found == scope.as_ref()
                    && matches!(state, OptionState::Set | OptionState::Managed)
                    && split_option_name(name.as_str()).starts_with(&above)
            })
            .map(|(_, name, _)| json!(name))
            .collect()
    }

    /// Without a priority of its own, because one would delete what other files set in the entry.
    pub(super) fn stage_empty(&mut self, entry: OptionName, host: &str, scope: &str) -> String {
        self.stage(
            entry,
            ManagedOption::typed("submodule", "{ }"),
            &json!({ "mode": "expression", "host": host, "specialisation": scope }),
        )
    }

    pub(super) fn drop_entry(&mut self, entry: &str) {
        log::info!("staging the removal of {entry}");

        self.change_entry(entry, |changes, name, managed| {
            changes.stage_reset(name, managed);
        });
    }

    pub(super) fn keep_entry(&mut self, entry: &str) {
        self.change_entry(entry, |changes, name, _| {
            changes.unstage(&ChangeKey::Option(name));
        });
    }

    fn change_entry(
        &mut self,
        entry: &str,
        change: impl Fn(&mut StagedChanges, OptionName, &ManagedState),
    ) {
        let above = split_option_name(entry);

        let found: Vec<(Option<SpecialisationName>, OptionName)> = self
            .option_states()
            .filter(|(_, name, _)| split_option_name(name.as_str()).starts_with(&above))
            .map(|(scope, name, _)| (scope.cloned(), name.clone()))
            .collect();

        for (scope, name) in found {
            let scope = scope.as_ref();
            change(self.changes.of_mut(scope), name, self.managed.of(scope));
        }

        self.normalize();
        self.refresh();
    }

    /// Every saved or staged option, once for each place that sets it.
    fn option_states(
        &self,
    ) -> impl Iterator<Item = (Option<&SpecialisationName>, &OptionName, OptionState)> {
        let scopes = self.known_specialisations().into_iter().map(Some);

        core::iter::once(None).chain(scopes).flat_map(|scope| {
            let (changes, managed) = (self.changes.of(scope), self.managed.of(scope));

            let names: BTreeSet<&OptionName> = changes
                .options()
                .keys()
                .chain(managed.options.keys())
                .collect();

            names
                .into_iter()
                .map(move |name| (scope, name, changes.option_state(name, managed)))
        })
    }
}

pub(in crate::models) fn risk_of(parent: &str, label: &str) -> Risk {
    risk(parent, label, std::env::var("USER").ok().as_deref())
}

fn risk(parent: &str, label: &str, login: Option<&str>) -> Risk {
    match parent {
        "users.users" if login == Some(label) => Risk::User,
        "fileSystems" if matches!(label, "/" | "/boot" | "/nix") => Risk::Mount,
        _ => Risk::None,
    }
}

#[cfg(test)]
mod tests;
