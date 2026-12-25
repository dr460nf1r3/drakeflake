use serde_json::json;

use super::model_with_managed;
use crate::models::changes::ChangeModel;

#[test]
fn a_single_value_of_a_specialisation_takes_no_priority() {
    let mut model = model_with_managed();
    let settings = json!({ "priority": "force", "host": "alpha", "specialisation": "gaming" });

    let choices = |asked: &ChangeModel, type_name: &str| {
        let offered = asked.priority_choices(
            type_name.to_owned(),
            String::new(),
            "typed".to_owned(),
            "gaming".to_owned(),
        );

        offered["choices"].as_array().unwrap().len()
    };

    assert_eq!(choices(&model, "signed integer"), 0);
    assert_eq!(choices(&model, "list of string"), 4);

    let refused = model.stage_setting(
        "b.port".to_owned(),
        "signed integer".to_owned(),
        "80".to_owned(),
        settings,
    );

    assert_eq!(refused, "");
    let staged = model.setting("b.port".to_owned(), "gaming".to_owned());
    assert_eq!(staged["settings"]["priority"], "");
    assert_eq!(staged["settings"]["host"], "alpha");

    let before = json!({ "priority": "before", "specialisation": "gaming" });
    let list_refused = model.stage_setting(
        "b.names".to_owned(),
        "list of string".to_owned(),
        "x".to_owned(),
        before,
    );

    assert_eq!(list_refused, "");
    let list = model.setting("b.names".to_owned(), "gaming".to_owned());
    assert_eq!(list["settings"]["priority"], "before");
}
