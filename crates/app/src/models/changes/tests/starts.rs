use drakeflake_state::{ManagedOption, Priority};
use serde_json::{Value, json};

use super::model_with_managed;
use crate::models::changes::ChangeModel;

const NAMES: &str = "list of string";

fn start(model: &ChangeModel, about: &Value) -> Value {
    start_in(model, "", about)
}

fn start_in(model: &ChangeModel, scope: &str, about: &Value) -> Value {
    let mut known = json!({ "type": NAMES, "defined": true });

    for (key, value) in about.as_object().unwrap() {
        known[key] = value.clone();
    }

    model.field_start("a.names".to_owned(), scope.to_owned(), known)
}

fn stage(model: &mut ChangeModel, text: &str, priority: &str) {
    let refused = model.stage_setting(
        "a.names".to_owned(),
        NAMES.to_owned(),
        text.to_owned(),
        json!({ "priority": priority }),
    );

    assert_eq!(refused, "");
}

fn save(model: &mut ChangeModel, text: &str, priority: Option<Priority>) {
    let option = ManagedOption {
        priority,
        ..ManagedOption::typed(NAMES, text)
    };

    model.managed.options.insert("a.names".into(), option);
}

#[test]
fn an_addition_starts_without_what_is_set() {
    let model = model_with_managed();

    for priority in ["", "merge", "before", "after"] {
        let found = start(&model, &json!({ "current": "x\ny", "priority": priority }));
        assert_eq!(found["text"], "", "{priority}");
        assert_eq!(found["adds"], true, "{priority}");
        assert_eq!(found["others"], json!(["x", "y"]), "{priority}");
    }

    let replacing = start(&model, &json!({ "current": "x\ny", "priority": "replace" }));
    assert_eq!(replacing["text"], "x\ny");
    assert_eq!(replacing["adds"], false);
}

#[test]
fn a_saved_addition_is_not_counted_as_set_by_others() {
    let mut model = model_with_managed();
    save(&mut model, "y", None);

    let adding = start(&model, &json!({ "current": "x\ny" }));
    assert_eq!(adding["text"], "y");
    assert_eq!(adding["others"], json!(["x"]));

    let replacing = start(&model, &json!({ "current": "x\ny", "priority": "replace" }));
    assert_eq!(replacing["text"], "x\ny");

    stage(&mut model, "y\nz", "");
    let staged = start(&model, &json!({ "current": "x\ny", "priority": "replace" }));
    assert_eq!(staged["text"], "x\ny\nz");

    model.stage_reset("a.names".to_owned());
    let reset = start(&model, &json!({ "current": "x\ny" }));
    assert_eq!(reset["text"], "");
    assert_eq!(reset["others"], json!(["x"]));
}

#[test]
fn a_saved_replacement_hides_what_others_set() {
    let mut model = model_with_managed();
    save(&mut model, "y", Some(Priority::Replace));

    for priority in ["replace", "merge"] {
        let found = start(&model, &json!({ "current": "y", "priority": priority }));
        assert_eq!(found["text"], "y", "{priority}");
        assert_eq!(found["others"], json!([]), "{priority}");
    }
}

#[test]
fn a_specialisation_adds_to_what_is_saved() {
    let mut model = model_with_managed();
    save(&mut model, "y", None);

    let found = start_in(&model, "gaming", &json!({ "current": "x\ny" }));
    assert_eq!(found["text"], "");
    assert_eq!(found["others"], json!(["x", "y"]));
}

#[test]
fn a_default_stays_in_the_field() {
    let mut model = model_with_managed();
    let about = |default: &str| json!({ "current": "x", "default": default, "defined": false });

    for default in [r#"[ "x" ]"#, "config.a.others", "[\n  \"x\"\n]"] {
        let found = start(&model, &about(default));
        assert_eq!(found["text"], "x", "{default}");
        assert_eq!(found["others"], json!([]), "{default}");
        assert_eq!(found["fromDefault"], true, "{default}");
    }

    let of_a_module = start(&model, &about("[ ]"));
    assert_eq!(of_a_module["text"], "");
    assert_eq!(of_a_module["others"], json!(["x"]));

    stage(&mut model, "x\nz", "");
    let staged = start(&model, &about(r#"[ "x" ]"#));
    assert_eq!(staged["text"], "x\nz");
    assert_eq!(staged["others"], json!([]));
}

#[test]
fn numbers_are_separated_by_spaces() {
    let mut model = model_with_managed();
    let ports = "list of 16 bit unsigned integer; between 0 and 65535 (both inclusive)";
    let about = json!({ "type": ports, "current": "22 80", "priority": "replace" });

    assert_eq!(start(&model, &about)["byWords"], true);

    model.stage_option("a.names".to_owned(), ports.to_owned(), "443".to_owned());
    assert_eq!(start(&model, &about)["text"], "22 80 443");
}

#[test]
fn a_single_value_starts_with_the_current_one() {
    let model = model_with_managed();
    let about = json!({ "type": "signed integer", "current": "5" });
    let found = start(&model, &about);

    assert_eq!(found["text"], "5");
    assert_eq!(found["adds"], false);
    assert_eq!(found["others"], json!([]));

    let set = json!({ "type": "attribute set of string", "current": "{ a = 1; }" });
    assert_eq!(start(&model, &set)["text"], "");
}
