use serde_json::{Value, json};

use super::*;

fn asked(on: &str, more: &Value) -> Typed {
    let mut typed = json!({ "name": "a.b", "on": on });

    for (key, value) in more.as_object().unwrap() {
        typed[key] = value.clone();
    }

    serde_json::from_value(typed).unwrap()
}

fn untouched(on: &str, more: &Value) -> Option<Refusal> {
    asked(on, more).refusal(OptionState::Untouched)
}

#[test]
fn the_page_writes_conditions_that_the_form_does_not_know() {
    for (more, refusal) in [
        (json!({ "host": "alpha" }), Refusal::Scoped),
        (json!({ "priority": "force" }), Refusal::NotPlain),
        (json!({ "mode": "expression" }), Refusal::NotPlain),
    ] {
        assert_eq!(untouched("page", &more), None, "{more}");
        assert_eq!(untouched("form", &more), Some(refusal), "{more}");
    }

    let travel = json!({ "specialisation": "travel" });
    assert_eq!(untouched("page", &travel), Some(Refusal::Scoped));
    assert_eq!(untouched("form", &travel), Some(Refusal::Scoped));
}

#[test]
fn an_option_of_the_generated_file_stays_there() {
    for (state, page) in [
        (OptionState::Managed, Refusal::Managed),
        (OptionState::Set, Refusal::Staged),
        (OptionState::Reset, Refusal::Staged),
    ] {
        assert_eq!(asked("page", &json!({})).refusal(state), Some(page));
        assert_eq!(
            asked("form", &json!({})).refusal(state),
            Some(Refusal::Held)
        );
    }
}

#[test]
fn the_reason_of_the_file_is_passed_on() {
    let full = Some(Refusal::File("It is full.".to_owned()));
    let computed = json!({ "own": { "refusal": "It is full." } });
    assert_eq!(untouched("form", &computed), full);
    assert_eq!(untouched("form", &json!({ "closed": "It is full." })), full);

    let set = json!({ "closed": "It is full.", "own": { "refusal": "" } });
    assert_eq!(untouched("form", &set), None);
}
