use serde_json::json;

use super::model_with_managed;
use crate::models::changes::ChangeModel;

#[test]
fn a_typed_value_stays_out_of_own_files_while_the_app_holds_the_option() {
    let mut model = model_with_managed();
    let refusal = |held: &ChangeModel, name: &str| held.own_refusal(json!({ "name": name }));

    assert!(refusal(&model, "a.enable").contains("manages"));
    assert_eq!(refusal(&model, "b.port"), "");

    model.stage_option(
        "b.port".to_owned(),
        "signed integer".to_owned(),
        "80".to_owned(),
    );
    assert!(refusal(&model, "b.port").contains("staged change"));
    assert_ne!(model.own_refusal(json!({ "mode": "raw" })), "");
}

#[test]
fn the_text_is_read_as_the_page_takes_it() {
    let model = ChangeModel::default();
    let problem = |text: &str, mode: &str| {
        model.validate(
            "signed integer".to_owned(),
            text.to_owned(),
            mode.to_owned(),
        )
    };

    assert_eq!(problem("80", "typed"), "");
    assert_ne!(problem("config.a", "typed"), "");
    assert_eq!(problem("config.a", "expression"), "");
    assert_ne!(problem("config.", "expression"), "");
}
