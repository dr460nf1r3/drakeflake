use drakeflake_file::{SettingsInput, StageError};
use drakeflake_render::OptionName;
use drakeflake_state::ManagedOption;
use serde_json::{Value, json};

use super::OwnFiles;
use crate::hub::ownfiles::{Placement, Request};

impl OwnFiles {
    pub fn list_places(&mut self, setting: &Value) {
        match placement_of(setting) {
            Ok(placement) => {
                self.want(placement.name.clone(), Some(placement.clone()));
                self.listing = Some(self.hub.list_places(placement));
            }
            Err(error) => {
                self.want(OptionName::default(), None);
                self.targets_error = error.to_string();
            }
        }
    }

    pub(super) fn want(&mut self, option: OptionName, placement: Option<Placement>) {
        if let Some(token) = self.listing.take() {
            token.cancel();
        }

        self.targets.clear();
        self.targets_error.clear();
        self.wanted = option;
        self.placement = placement;
    }

    pub fn plan_adoption(&mut self) {
        if let Some(adoption) = self.adoption.clone() {
            self.request(Request::Adopt {
                option: adoption.option,
                file: adoption.file,
            });
        }
    }

    pub(super) fn adoption_view(&self) -> Value {
        self.adoption.as_ref().map_or(
            Value::Null,
            |adoption| json!({ "option": adoption.option.name, "refusal": adoption.refusal }),
        )
    }
}

fn placement_of(setting: &Value) -> Result<Placement, StageError> {
    let text = |key: &str| setting.get(key).and_then(Value::as_str).unwrap_or_default();
    let name = OptionName::from(text("name"));
    let option = ManagedOption::typed(text("type"), text("input"));

    let files = setting
        .get("files")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(Into::into)
        .collect();

    Ok(Placement {
        option: SettingsInput::try_from(setting)?.apply(name.as_str(), option)?,
        name,
        files,
        merged: setting
            .get("merged")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

#[cfg(test)]
mod tests;
