use serde_json::Value;

use super::model_with_managed;
use super::staging::stage;
use crate::hub::{ChangesMsg, Staged};

#[test]
fn an_undone_clear_keeps_what_was_staged_since() {
    let mut model = model_with_managed();
    stage(&mut model, "b.port", "80", Value::Null);
    stage(&mut model, "c.port", "81", Value::Null);
    model.clear();
    stage(&mut model, "b.port", "90", Value::Null);

    model.restore_cleared();
    assert_eq!(model.staged_input("b.port".to_owned()), "90");
    assert_eq!(model.staged_input("c.port".to_owned()), "81");

    model.unstage("option:c.port".to_owned());
    model.restore_cleared();
    assert_eq!(model.option_state("c.port".to_owned()), "");
}

#[test]
fn a_save_that_is_taken_back_is_staged_again() {
    let mut model = model_with_managed();
    let before = model.managed.clone();
    stage(&mut model, "b.port", "80", Value::Null);
    let saved = model.plan();

    model.handle(ChangesMsg::Saved(saved.clone()));
    model.normalize();
    assert_eq!(model.option_state("b.port".to_owned()), "managed");

    model.handle(ChangesMsg::Saved(before));
    model.handle(ChangesMsg::TakenBack(saved.clone()));
    assert_eq!(model.option_state("b.port".to_owned()), "set");
    assert_eq!(model.staged_input("b.port".to_owned()), "80");

    model.clear();
    model.handle(ChangesMsg::TakenBack(saved));
    assert_eq!(model.option_state("b.port".to_owned()), "");
}

#[test]
fn another_system_ends_the_undo() {
    let mut model = model_with_managed();
    stage(&mut model, "b.port", "80", Value::Null);
    model.clear();

    model.handle(ChangesMsg::Reset(Staged::Drop));
    model.restore_cleared();

    assert_eq!(model.row_count(), 0_i32);
}
