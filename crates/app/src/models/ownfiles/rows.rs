use serde_json::{Value, json};

use super::Stage;
use crate::hub::changeset::{FileError, Verdict};
use crate::hub::ownfiles::{OwnFileError, OwnPlan, Place};
use crate::models::file_changes::change_row;

pub fn place_entry(place: &Place) -> (String, Value) {
    let (input, refusal) = match &place.input {
        Ok(input) => (input.as_str(), String::new()),
        Err(error) => ("", error.to_string()),
    };

    (
        place.file.to_string_lossy().into_owned(),
        json!({
            "input": input,
            "refusal": refusal,
            "expression": place.expression,
            "removalRefusal": place.removal.as_ref().err(),
            "generated": matches!(
                place.input,
                Err(OwnFileError::File(FileError::Generated(_)))
            ),
        }),
    )
}

pub fn plan_rows(plan: &OwnPlan) -> Value {
    let own = plan
        .changes
        .own()
        .iter()
        .zip(&plan.hosts)
        .map(|(change, hosts)| with_hosts(change_row(change), &hosts.names, hosts.incomplete));

    let generated = plan
        .changes
        .generated()
        .iter()
        .map(|change| with_hosts(change_row(change), &[], false));

    own.chain(generated).collect()
}

fn with_hosts(mut row: Value, names: &[String], incomplete: bool) -> Value {
    if let Some(fields) = row.as_object_mut() {
        fields.insert("hosts".to_owned(), json!(names.join(", ")));
        fields.insert("incomplete".to_owned(), json!(incomplete));
    }

    row
}

pub fn outcome(reached: &Stage) -> Value {
    let (state, option, detail) = match reached {
        Stage::Idle => ("", "", ""),
        Stage::Writing => ("writing", "", ""),
        Stage::Checking => ("checking", "", ""),
        Stage::Checked(Verdict::AsWanted) => ("done", "", ""),
        Stage::Checked(Verdict::Different { option, value }) => {
            ("different", option.as_str(), value.as_str())
        }
        Stage::Checked(Verdict::Broken { option, error }) => {
            ("broken", option.as_str(), error.as_str())
        }
        Stage::Checked(Verdict::Remains { option, files }) => {
            ("remains", option.as_str(), files.as_str())
        }
        Stage::Checked(Verdict::Unknown(reason)) => ("unknown", "", reason.as_str()),
        Stage::NotWritten => ("failed", "", ""),
        Stage::Undone => ("undone", "", ""),
    };

    json!({ "state": state, "option": option, "detail": detail })
}
