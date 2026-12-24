use serde_json::json;

use super::super::tests::ready;
use super::*;
use crate::hub::fleet::FleetMsg;

fn states(alpha: ChoreState) -> FleetMsg {
    FleetMsg::Upkeep(ChoreStates::from([("alpha".to_owned(), alpha)]))
}

#[test]
fn a_run_names_each_node_and_its_end() {
    let mut model = FleetModel::default();
    ready(&mut model);
    model.upkeep.running = true;

    model.handle(states(ChoreState::Done(Some("812.40 MiB".to_owned()))));
    assert_eq!(model.nodes()[0]["upkeep"], "done");
    assert_eq!(model.nodes()[0]["upkeep_detail"], "812.40 MiB");

    model.forget_results();
    assert_eq!(model.nodes()[0]["upkeep"], "done", "a running one stays");

    model.handle(FleetMsg::UpkeepEnded(Outcome::Succeeded));
    assert_eq!(model.upkeep_json()["running"], false);
    assert_eq!(model.upkeep_json()["result"], "succeeded");

    model.forget_results();
    assert_eq!(model.nodes()[0]["upkeep"], "");
}

/// In a deploy an empty list means every node. Here it must never do that.
#[test]
fn an_empty_or_unknown_choice_starts_nothing() {
    let mut model = FleetModel::default();
    ready(&mut model);

    for (names, chore, number) in [
        (json!([]), "restart", 1_i32),
        (json!("alpha"), "restart", 1_i32),
        (json!(["nobody"]), "collect", 30_i32),
        (json!(["alpha"]), "restart", 0_i32),
        (json!(["alpha"]), "collect", 0_i32),
        (json!(["alpha"]), "format", 1_i32),
    ] {
        let refusal = model.start_upkeep(&names, chore, number);

        assert!(!refusal.is_empty(), "{names} {chore} {number}");
        assert_eq!(model.upkeep_json()["running"], false);
    }
}
