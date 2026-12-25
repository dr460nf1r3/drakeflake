use drakeflake_render::OptionName;
use serde::Serialize;

use crate::hub::editor::Location;
use crate::models::value_state::ValueState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the flags are separate keys of the JSON that QML reads"
)]
pub(super) struct OptionDetails<'a> {
    pub name: &'a OptionName,
    pub description: &'a str,
    #[serde(rename = "type")]
    pub type_name: &'a str,
    pub kind: &'static str,
    pub nullable: bool,
    pub merges: bool,
    pub choices: Vec<String>,
    pub min: Option<i64>,
    pub max: Option<i64>,
    pub default: Option<&'a str>,
    pub example: Option<&'a str>,
    pub declarations: &'a [String],
    pub read_only: bool,
    pub templated: bool,
    pub user_files: &'a [String],
    pub locations: &'a [Location],
    /// Set for a password, which ends in the Nix store. Empty without an option that reads a file.
    pub secret_file: Option<String>,
    #[serde(flatten)]
    pub value: ValueDetails,
}

#[derive(Serialize)]
pub(super) struct ValueDetails {
    #[serde(rename = "valueState")]
    pub state: ValueState,
    #[serde(rename = "valueDisplay")]
    pub display: String,
    #[serde(rename = "valueInput")]
    pub input: Option<String>,
    #[serde(rename = "valueError")]
    pub error: String,
}

impl ValueDetails {
    pub(super) const fn without(state: ValueState) -> Self {
        Self {
            state,
            display: String::new(),
            input: None,
            error: String::new(),
        }
    }

    pub(super) const fn failed(error: String) -> Self {
        Self {
            state: ValueState::Error,
            display: String::new(),
            input: None,
            error,
        }
    }
}
