use drakeflake_file::{SettingsInput, StageError};
use drakeflake_render::OptionName;
use drakeflake_state::ManagedOption;
use serde_json::{Value, json};

use super::OwnFilesModel;
use crate::hub::ownfiles::{Placement, Renaming};

impl OwnFilesModel {
    pub(super) fn want(&mut self, option: OptionName, placement: Option<Placement>) {
        if let Some(token) = self.listing.take() {
            token.cancel();
        }

        self.targets.clear();
        self.targets_error.clear();
        self.wanted = option;
        self.placement = placement;
    }

    pub(super) fn adoption_view(&self) -> Value {
        self.adoption.as_ref().map_or(
            Value::Null,
            |adoption| json!({ "option": adoption.option.name, "refusal": adoption.refusal }),
        )
    }
}

pub fn placement_of(setting: &Value) -> Result<Placement, StageError> {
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

pub fn renamings_of(renamings: &Value) -> Vec<Renaming> {
    renamings
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|each| {
            let text = |key: &str| each.get(key)?.as_str();

            Some(Renaming {
                from: text("from")?.into(),
                to: text("to")?.into(),
                file: text("file")?.into(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
