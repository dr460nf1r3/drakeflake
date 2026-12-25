use drakeflake_fleet::Space;
use drakeflake_impact::FirewallChange;
use drakeflake_state::ManagedOption;
use serde_json::json;

use super::*;
use crate::hub::{ChangesMsg, Staged};
use crate::models::changes::ManagedRead;
use crate::models::recorded;

fn report(before: Value, after: Value) -> ImpactMsg {
    ImpactMsg::Ended(Ending::Compared(Box::new(Report {
        settings: vec![SettingChange {
            name: "a.enable".into(),
            before: Some(before),
            after: Some(after),
        }],
        ..Report::default()
    })))
}

pub fn every_form() -> impl Iterator<Item = Value> {
    let compared = |firewall| {
        let setting = |before, after| SettingChange {
            name: "a.enable".into(),
            before,
            after,
        };

        ImpactMsg::Ended(Ending::Compared(Box::new(Report {
            impact: recorded::impact(firewall),
            settings: vec![
                setting(Some(json!(false)), Some(json!(true))),
                setting(None, None),
            ],
        })))
    };

    [
        ImpactMsg::Here(true),
        ImpactMsg::At(Step::Build),
        compared(Some(recorded::ports())),
        compared(Some(FirewallChange::TurnedOn)),
        compared(None),
        ImpactMsg::Ended(Ending::NoRoom(Space { need: 2, free: 1 })),
    ]
    .into_iter()
    .map(|message| {
        let mut check = Check::default();
        check.start(ManagedState::default());
        check.handle(message);
        check.json(&ManagedState::default(), true)
    })
}

/// A model with one staged change and a finished check of it.
fn checked() -> ChangeModel {
    let mut model = ChangeModel {
        managed_read: ManagedRead::Done,
        ..ChangeModel::default()
    };

    model.impact.handle(ImpactMsg::Here(true));
    model.stage_option("a.enable".into(), "boolean".into(), "true".into());
    let plan = model.plan();
    model.impact.start(plan);
    model.impact.handle(report(json!(false), json!(true)));
    model
}

#[test]
fn a_result_is_old_once_the_staged_changes_differ() {
    let mut model = checked();
    let value = model.impact();
    assert_eq!(value["state"], "compared");
    assert_eq!(value["old"], false);
    assert_eq!(value["report"]["settings"][0]["before"], "false");

    model.stage_package("git".into(), true);
    assert_eq!(model.impact()["old"], true);

    model.stage_package("git".into(), false);
    assert_eq!(model.impact()["old"], false);
}

#[test]
fn a_save_makes_a_finished_check_old_and_leaves_a_running_one() {
    let mut model = checked();
    let plan = model.plan();
    model.handle(ChangesMsg::Saved(plan.clone()));
    assert_eq!(model.impact()["old"], true);

    model.impact.start(plan.clone());
    model.handle(ChangesMsg::Saved(plan));
    assert_eq!(model.impact()["state"], "running");
    assert_eq!(model.impact()["old"], false);
}

#[test]
fn a_switch_to_another_system_makes_the_result_old() {
    let mut model = checked();
    let runs = |system: &str| ImpactMsg::Runs(Some(system.into()));

    for (system, old) in [("a", false), ("a", false), ("b", true)] {
        model.impact.handle(runs(system));
        assert_eq!(model.impact()["old"], old, "{system}");
    }

    // The new check compares with what runs now.
    let plan = model.plan();
    model.impact.start(plan);
    model.impact.handle(report(json!(false), json!(true)));
    model.impact.handle(runs("c"));
    assert_eq!(model.impact()["old"], false);
}

#[test]
fn another_flake_has_no_result_even_when_the_check_ends_late() {
    let mut model = checked();
    let plan = model.plan();
    model.impact.start(plan);
    model.handle(ChangesMsg::Reset(Staged::Drop));
    model.impact.handle(ImpactMsg::At(Step::Compare));
    model.impact.handle(report(json!("a"), json!("b")));

    assert_eq!(model.impact()["state"], "none");
    assert_eq!(model.impact()["available"], false);
}

#[test]
fn a_cancelled_check_leaves_nothing_and_a_failed_one_says_so() {
    let mut check = Check::default();
    let state = |found: &Check| found.json(&ManagedState::default(), false)["state"].clone();

    check.start(ManagedState::default());
    check.handle(ImpactMsg::Ended(Ending::Stopped(Outcome::Failed)));
    assert_eq!(state(&check), "failed");

    check.start(ManagedState::default());
    check.handle(ImpactMsg::Ended(Ending::Stopped(Outcome::Cancelled)));
    assert_eq!(state(&check), "none");
}

#[test]
fn a_setting_without_effect_is_marked() {
    let setting = |before, after| {
        setting_json(&SettingChange {
            name: "a".into(),
            before,
            after,
        })["same"]
            .clone()
    };

    assert_eq!(setting(Some(json!("a")), Some(json!("a"))), true);
    assert_eq!(setting(Some(json!("a")), Some(json!("b"))), false);
    assert_eq!(setting(None, None), false);
}

#[test]
fn only_a_staged_path_asks_for_a_save() {
    let mut model = checked();
    assert_eq!(model.impact()["saves_first"], false);

    model
        .managed
        .options
        .insert("b.file".into(), ManagedOption::typed("path", "./b"));
    model.stage_setting(
        "a.file".into(),
        "path".into(),
        "./a".into(),
        json!({ "mode": "expression" }),
    );
    assert_eq!(model.impact()["saves_first"], true);
}
