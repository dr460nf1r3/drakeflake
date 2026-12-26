use serde_json::{Value, json};

use super::*;
use crate::hub::editor::Location;
use crate::hub::explain::{ExplainMsg, Explained};
use crate::models::recorded;

pub(super) fn explain(model: &mut ConsoleModel, message: ExplainMsg) {
    post(model, ConsoleMsg::Explain(message));
}

pub(super) fn traced(model: &mut ConsoleModel, places: Option<Vec<Location>>) {
    let reply = model.explanations.request.pretend((), Ok(places));
    explain(model, ExplainMsg::Trace(reply));
}

fn found(name: &str) -> Box<Explained> {
    Box::new(Explained {
        key: "undefined-variable",
        name: name.to_owned(),
        ..Explained::default()
    })
}

#[test]
fn the_next_operation_drops_the_explanation_of_the_last() {
    let mut model = ConsoleModel::default();
    explain(&mut model, ExplainMsg::Run(Some(found("pkgs"))));
    explain(&mut model, ExplainMsg::Load(Some(found("lib"))));
    assert_eq!(model.explanations()["run"]["name"], json!("pkgs"));

    explain(&mut model, ExplainMsg::Run(None));
    assert_eq!(model.explanations()["run"], Value::Null);
    assert_eq!(model.explanations()["load"]["name"], json!("lib"));
}

#[test]
fn a_load_is_explained_by_its_first_error() {
    let mut model = ConsoleModel::default();
    explain(&mut model, ExplainMsg::Load(Some(found("first"))));
    explain(&mut model, ExplainMsg::Load(Some(found("second"))));
    assert_eq!(model.explanations()["load"]["name"], json!("first"));

    explain(&mut model, ExplainMsg::Load(None));
    explain(&mut model, ExplainMsg::Load(Some(found("second"))));
    assert_eq!(model.explanations()["load"]["name"], json!("second"));
}

#[test]
fn a_trace_belongs_to_the_run_it_was_made_for() {
    let state = |model: &ConsoleModel| model.explanations()["trace"]["state"].clone();
    let mut model = ConsoleModel::default();
    assert_eq!(state(&model), json!(""));

    traced(&mut model, Some(vec![recorded::location()]));
    assert_eq!(state(&model), json!("places"));
    assert_eq!(
        model.explanations()["trace"]["places"][0]["display"],
        json!("own.nix")
    );

    traced(&mut model, None);
    assert_eq!(state(&model), json!("evaluates"));

    explain(&mut model, ExplainMsg::Run(None));
    assert_eq!(state(&model), json!(""));
}
