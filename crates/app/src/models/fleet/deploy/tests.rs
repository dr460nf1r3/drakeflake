use drakeflake_fleet::Broken;

use super::super::compare::Asked;
use super::super::tests::node;
use super::*;
use crate::hub::fleet::{FleetMsg, FleetNodes, Reload, RolledBack};

fn model() -> FleetModel {
    let mut model = FleetModel::default();
    model.handle(FleetMsg::Detected);
    model.handle(FleetMsg::Ready(FleetNodes {
        nodes: vec![
            node("alpha", Some("192.0.2.11"), &[]),
            node("beta", Some("192.0.2.12"), &[]),
            node("gamma", None, &[]),
            node("lab", None, &[]),
            node("two words", Some("192.0.2.13"), &[]),
            Node {
                name: "delta".to_owned(),
                target_host: Some("192.0.2.14".to_owned()),
                broken: Some(Broken {
                    first_line: Some("delta has no system yet".to_owned()),
                }),
                ..Node::default()
            },
        ],
        local_host: Some("gamma".to_owned()),
        version: "0.6.0".to_owned(),
        flake: "/flake".to_owned(),
    }));
    model
}

#[test]
fn the_plan_leaves_out_nodes_that_cannot_be_deployed() {
    let plan = model().deploy_plan(json!([]), json!({}), json!({}));

    assert_eq!(plan["nodes"], json!(["alpha", "beta"]));
    assert_eq!(
        plan["left_out"],
        json!([
            { "name": "gamma", "reason": "this_machine" },
            { "name": "lab", "reason": "local_only" },
            { "name": "two words", "reason": "unsafe_name" },
            { "name": "delta", "reason": "does_not_evaluate" },
        ])
    );
    assert_eq!(
        plan["command"],
        "colmena --color never apply --verbose --on alpha,beta switch"
    );
    assert_eq!(plan["error"], "");
    assert_eq!(plan["unsaved"], 0_i32);
}

#[test]
fn the_plan_names_only_the_checked_nodes_and_the_options() {
    let options = json!({
        "goal": "dry_activate",
        "nix_options": [{ "name": "max-jobs", "value": "4 cores" }],
    });

    let plan = model().deploy_plan(json!(["beta", "lab", "missing"]), options, json!({}));

    assert_eq!(plan["nodes"], json!(["beta"]));
    assert_eq!(
        plan["left_out"],
        json!([{ "name": "lab", "reason": "local_only" }])
    );
    assert_eq!(
        plan["command"],
        "colmena --color never apply --verbose --nix-option max-jobs '4 cores' --on beta dry-activate"
    );
}

#[test]
fn the_plan_names_the_waves_and_the_nodes_with_a_safety_timer() {
    let options = json!({ "canary": ["beta"], "safety_timer": true });
    let own = json!({ "alpha": { "goal": "boot" } });

    let plan = model().deploy_plan(json!([]), options, own);

    assert_eq!(plan["error"], "");
    assert_eq!(plan["waves"], json!([["beta"], ["alpha"]]));
    assert_eq!(plan["guarded"], json!(["beta"]));
    assert_eq!(
        plan["command"],
        "colmena --color never apply --verbose --no-keys --on beta dry-activate\n\
         colmena --color never apply --verbose --on beta upload-keys\n\
         colmena --color never apply --verbose --on alpha boot"
    );
}

#[test]
fn a_bad_option_has_no_command_and_says_why() {
    let options = json!({ "nix_options": [{ "name": "-x", "value": "1" }] });

    let plan = model().deploy_plan(json!([]), options, json!({}));

    assert_eq!(plan["command"], "");
    assert!(
        plan["error"]
            .as_str()
            .unwrap()
            .starts_with("These deploy options cannot be used")
    );
}

#[test]
fn the_plan_counts_the_unsaved_changes() {
    let model = model();
    model.hub.set_unsaved_changes(2);

    assert_eq!(
        model.deploy_plan(json!([]), json!({}), json!({}))["unsaved"],
        2_i32
    );
}

#[test]
fn a_refused_deploy_does_not_start() {
    let mut model = model();

    let refusal = model.deploy(json!(["alpha"]), json!({}), json!({}));

    assert_ne!(refusal, "");
    assert!(!model.deploying());
    assert_eq!(model.nodes()[0]["deploy"], "");
}

#[test]
fn a_running_deploy_ignores_a_second_one() {
    let mut model = model();
    model.deploying = true;

    assert_eq!(model.deploy(json!(["alpha"]), json!({}), json!({})), "");
    assert!(model.progress.is_empty());
}

#[test]
fn progress_fills_the_rows() {
    let mut model = model();
    model.deploying = true;

    model.handle(FleetMsg::Progress(NodeStates::from([
        ("alpha".to_owned(), NodeProgress::Activating),
        (
            "beta".to_owned(),
            NodeProgress::Failed(Some("Child process exited with error code: 255".to_owned())),
        ),
        (
            "gamma".to_owned(),
            NodeProgress::NotStarted(Skipped::EarlierRunFailed),
        ),
    ])));

    let nodes = model.nodes();
    assert_eq!(nodes[0]["deploy"], "activating");
    assert_eq!(nodes[0]["deploy_error"], "");
    assert_eq!(nodes[0]["deploy_skipped"], "");
    assert_eq!(nodes[2]["deploy"], "not_started");
    assert_eq!(nodes[2]["deploy_skipped"], "earlier_run_failed");
    assert_eq!(nodes[0]["deployable"], true);
    assert_eq!(nodes[1]["deploy"], "failed");
    assert_eq!(
        nodes[1]["deploy_error"],
        "Child process exited with error code: 255"
    );
    assert_eq!(nodes[2]["deployable"], false);
}

#[test]
fn the_end_of_a_deploy_compares_again_only_after_the_user_asked() {
    let mut model = model();
    model.deploying = true;

    model.handle(FleetMsg::Deployed(Outcome::Failed));

    assert!(!model.deploying());
    assert_eq!(model.deploy_result(), "failed");
    assert_eq!(model.compare_message(), "");

    model.asked = Asked::Yes;
    model.handle(FleetMsg::Deployed(Outcome::Succeeded));

    assert_eq!(model.deploy_result(), "succeeded");
    assert_ne!(model.compare_message(), "");
}

#[test]
fn dismissing_clears_finished_results_and_keeps_a_running_roll_back() {
    let mut model = model();
    model.handle(FleetMsg::Deployed(Outcome::Failed));
    model.take_rolled_back("alpha".to_owned(), &RolledBack::Cancelled);

    model.dismiss_results();

    assert_eq!(model.deploy_result(), "");
    assert_eq!(model.rollback_json()["result"], "");

    model.rollback = LastRollback::running_on("beta");
    model.dismiss_results();

    assert_eq!(model.rollback_json()["node"], "beta");
}

#[test]
fn a_plain_command_stays_unquoted() {
    let args = ["apply".to_owned(), "--on".to_owned(), "a,b".to_owned()];

    assert_eq!(command_line(PROGRAM, &args), "colmena apply --on a,b");
    assert_eq!(command_line(PROGRAM, &[]), "");
    assert_eq!(command_line(PROGRAM, &[String::new()]), "colmena ''");
}

/// qtbridge hands every QML number over as a float.
#[test]
fn numbers_from_qml_arrive_as_floats_and_still_count() {
    let options = json!({ "goal": "boot", "parallel": 2.0_f64, "eval_node_limit": 0.0_f64 });

    let plan = model().deploy_plan(json!(["alpha"]), options, json!({}));

    assert_eq!(plan["error"], "");
    assert_eq!(
        plan["command"],
        "colmena --color never apply --verbose --parallel 2 --on alpha boot"
    );
}

/// Rows kept over a reload can name nodes the flake no longer has.
#[test]
fn no_deploy_while_the_hive_is_read_again() {
    let mut model = model();
    model.handle(FleetMsg::Reset(Reload::SameFlake));

    let refused = model.deploy(json!(["alpha"]), json!({}), json!({}));

    assert!(refused.starts_with("The hive is being read"), "{refused}");
    assert!(!model.deploying());
}

/// No names means every node, so names that cannot be read must never look like none.
#[test]
fn unreadable_names_deploy_no_node() {
    let plan = model().deploy_plan(json!([7_i32]), json!({}), json!({}));

    assert_eq!(plan["nodes"], json!([]));
    assert_eq!(plan["command"], "");
    assert_ne!(plan["error"], "");
}
