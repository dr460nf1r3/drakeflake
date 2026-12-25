use std::sync::Arc;

use drakeflake_render::OptionName;
use drakeflake_store::ValueSnapshot;
use drakeflake_validate::{OptionType, display_value, value_to_input};
use serde_json::{Value, json};

use super::details::{OptionDetails, ValueDetails};
use super::rows::is_error;
use super::{OptionModel, View};
use crate::hub::{EvalError, HomeEpoch, LoadGeneration, OptionsMsg};
use crate::models::value_state::ValueState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refresh {
    Nothing,
    Values,
    Search,
}

impl OptionModel {
    fn reevaluate_missing(&mut self, snapshot: &ValueSnapshot) {
        let missing: Vec<OptionName> = self
            .evaluated
            .keys()
            .filter(|name| snapshot.value(name).is_none())
            .cloned()
            .collect();

        self.evaluated.clear();

        if self.view == View::Configured {
            return;
        }

        for name in missing {
            log::debug!("{:?} options: evaluating {name} again", self.view);
            self.pending.insert(name.clone());
            self.hub.request_value(name);
        }
    }

    fn start_locating(&mut self, snapshot: Arc<ValueSnapshot>) {
        self.locations = Arc::default();

        let flake_dir = self.hub.target().and_then(|target| target.local_dir());
        let view = self.view;

        self.hub
            .spawn_background("option-locations", move |hub, _| {
                let locations = hub.locate_options(&snapshot, flake_dir.as_deref());
                view.mailbox(hub.mail()).post(OptionsMsg::Located {
                    snapshot,
                    locations,
                });
            });
    }

    fn on_value(
        &mut self,
        name: OptionName,
        result: Result<Value, EvalError>,
        generation: LoadGeneration,
    ) -> Refresh {
        if !self.hub.is_current(generation) {
            log::debug!("{:?} options: stale value of {name} dropped", self.view);
            return Refresh::Nothing;
        }

        if let Err(error) = &result {
            log::debug!("value of {name} failed: {error}");
        }

        self.pending.remove(&name);
        if self.view.is_tree() {
            self.tree.changed_values.push(name.clone());
        }

        self.evaluated.insert(name, result);
        Refresh::Values
    }

    fn on_home_value(
        &mut self,
        name: OptionName,
        result: Result<Value, EvalError>,
        generation: LoadGeneration,
        epoch: HomeEpoch,
    ) -> Refresh {
        if epoch != self.home_epoch {
            log::debug!(
                "{:?} options: value of {name} for another user dropped",
                self.view
            );
            return Refresh::Nothing;
        }

        self.on_value(name, result, generation)
    }

    fn reset(&mut self) -> Refresh {
        self.index = Arc::default();
        self.snapshot = None;
        self.evaluated.clear();
        self.pending.clear();
        self.locations = Arc::default();
        self.entries.reset();
        self.index_error.clear();
        self.values_error.clear();
        Refresh::Search
    }

    fn on_snapshot(&mut self, snapshot: Arc<ValueSnapshot>) -> Refresh {
        log::debug!("{:?} options: values loaded", self.view);
        self.reevaluate_missing(&snapshot);
        self.snapshot = Some(Arc::clone(&snapshot));
        self.values_error.clear();
        self.entries.next_round();
        self.start_locating(snapshot);

        if self.only_user || self.view.is_tree() {
            Refresh::Search
        } else {
            Refresh::Values
        }
    }

    pub(super) fn handle(&mut self, message: OptionsMsg) -> Refresh {
        match message {
            OptionsMsg::Reset => self.reset(),
            OptionsMsg::HomeReset { epoch } => {
                self.home_epoch = epoch;
                self.reset()
            }
            OptionsMsg::HomeValue {
                name,
                result,
                generation,
                epoch,
            } => self.on_home_value(name, result, generation, epoch),
            OptionsMsg::Index(index) => {
                log::debug!("{:?} options: index of {} options", self.view, index.len());
                self.index = index;
                self.index_error.clear();
                Refresh::Search
            }
            OptionsMsg::IndexError(error) => {
                log::warn!("{:?} options: no index: {error}", self.view);
                self.index_error = error;
                Refresh::Nothing
            }
            OptionsMsg::Snapshot(snapshot) => self.on_snapshot(snapshot),
            OptionsMsg::SnapshotError(error) => {
                log::warn!("{:?} options: no values: {error}", self.view);
                self.values_error = error;
                Refresh::Nothing
            }
            OptionsMsg::Value {
                name,
                result,
                generation,
            } => self.on_value(name, result, generation),
            OptionsMsg::TreeBuilt { number, tree } => {
                self.apply_built_tree(number, tree);
                Refresh::Nothing
            }
            OptionsMsg::Located {
                snapshot,
                locations,
            } => {
                if self
                    .snapshot
                    .as_ref()
                    .is_some_and(|current| Arc::ptr_eq(&snapshot, current))
                {
                    self.locations = locations;
                }

                Refresh::Nothing
            }
            OptionsMsg::Entries {
                parent,
                round,
                result,
            } => {
                self.entries.answer(parent, round, result);
                Refresh::Nothing
            }
        }
    }

    pub(super) fn details_value(&self, name: &OptionName) -> Value {
        let Some(info) = self.declaration(name) else {
            return json!({});
        };

        let entry = self.entry_locations(name);

        let entry_files: Vec<String> = entry
            .iter()
            .flatten()
            .map(|location| location.display.clone())
            .collect();

        let ty = OptionType::from(info.type_name.as_str());
        let (min, max) = ty.bounds();

        let values = self.row_values();
        json!(OptionDetails {
            name: &info.name,
            description: &info.description,
            type_name: &info.type_name,
            kind: ty.kind(),
            nullable: ty.nullable,
            merges: ty.merges(),
            choices: ty.choices(),
            min,
            max,
            default: info.default_text.as_deref(),
            example: info.example_text.as_deref(),
            declarations: &info.declarations,
            read_only: info.read_only,
            templated: info.templated,
            user_files: if entry_files.is_empty() {
                values.user_files(name)
            } else {
                &entry_files
            },
            locations: entry
                .as_deref()
                .unwrap_or_else(|| { self.locations.get(name).map_or(&[], Vec::as_slice) }),
            secret_file: self.secret_file(&info),
            value: self.value_details(name, &ty),
        })
    }

    pub(super) fn value_details(&self, name: &OptionName, ty: &OptionType) -> ValueDetails {
        let known = (
            self.evaluated.get(name),
            self.row_values().snapshot_value(name),
        );

        match known {
            (Some(Ok(Value::Null)), _)
                if !ty.nullable && self.index.get(name.as_str()).is_none() =>
            {
                ValueDetails::failed("The entry has no value for this option yet".to_owned())
            }
            (Some(Err(error)), _) => ValueDetails::failed(error.to_string()),
            (Some(Ok(value)), _) | (None, Some(value)) if is_error(value) => ValueDetails::failed(
                "This option fails to evaluate in the current configuration".to_owned(),
            ),
            (Some(Ok(value)), _) | (None, Some(value)) => ValueDetails {
                display: display_value(value),
                input: value_to_input(ty, value),
                ..ValueDetails::without(ValueState::Ready)
            },
            (None, None) if self.pending.contains(name) => {
                ValueDetails::without(ValueState::Loading)
            }
            (None, None) => ValueDetails::without(ValueState::Unknown),
        }
    }
}
