use std::collections::BTreeMap;

use drakeflake_fleet::{Cut, Finding, NodeProgress, NotComparable, Review, Space, UnitChanges};
use serde_json::json;

use super::super::FleetModel;
use super::super::tests::ready;
use super::{ShownReview, checks_json, node_json};
use crate::hub::Outcome;
use crate::hub::fleet::{FleetMsg, NodeChecks, Reload, Reviewed, UnitCheck};

fn running(model: &mut FleetModel) {
    model.review = ShownReview {
        running: true,
        command: "colmena apply --on alpha switch".to_owned(),
        ..ShownReview::default()
    };
}

#[test]
fn no_review_is_shown_before_one_is_asked() {
    assert_eq!(
        FleetModel::default().review(),
        json!({ "running": false, "command": "", "outcome": "", "nodes": [] })
    );
}

#[test]
fn a_running_review_lists_where_each_build_is() {
    let mut model = FleetModel::default();
    ready(&mut model);
    running(&mut model);

    model.handle(FleetMsg::ReviewProgress(BTreeMap::from([(
        "alpha".to_owned(),
        NodeProgress::Building,
    )])));

    let review = model.review();

    assert_eq!(review["running"], true);
    assert_eq!(
        review["nodes"],
        json!([{ "name": "alpha", "result": "", "progress": "building" }])
    );
}

#[test]
fn a_finished_review_names_each_result() {
    let mut model = FleetModel::default();
    ready(&mut model);
    running(&mut model);

    model.handle(FleetMsg::ReviewProgress(BTreeMap::from([(
        "beta".to_owned(),
        NodeProgress::Failed(Some("ssh: connect to host 192.0.2.12".to_owned())),
    )])));

    model.handle(FleetMsg::Reviewed(Reviewed {
        outcome: Outcome::Failed,
        nodes: BTreeMap::from([
            (
                "alpha".to_owned(),
                Review::Changes {
                    lines: vec!["<b>nginx</b>: 1.26.2 → 1.27.3".to_owned()],
                    cut: Cut::AtLimit,
                },
            ),
            ("beta".to_owned(), Review::BuildFailed),
            (
                "delta".to_owned(),
                Review::NotComparable(NotComparable::Nix("error: not valid".to_owned())),
            ),
            (
                "gamma".to_owned(),
                Review::Changes {
                    lines: Vec::new(),
                    cut: Cut::Whole,
                },
            ),
            ("lab".to_owned(), Review::Same),
        ]),
        checks: BTreeMap::new(),
    }));

    let review = model.review();
    let nodes = review["nodes"].as_array().unwrap();
    let results: Vec<&str> = nodes
        .iter()
        .map(|node| node["result"].as_str().unwrap())
        .collect();

    assert_eq!(review["running"], false);
    assert_eq!(review["outcome"], "failed");
    assert_eq!(review["command"], "colmena apply --on alpha switch");
    assert_eq!(
        results,
        [
            "changes",
            "build_failed",
            "not_comparable",
            "small_changes",
            "same"
        ]
    );
    assert_eq!(nodes[0]["lines"], json!(["<b>nginx</b>: 1.26.2 → 1.27.3"]));
    assert_eq!(nodes[0]["cut"], true);
    assert_eq!(nodes[1]["detail"], "ssh: connect to host 192.0.2.12");
    assert_eq!(nodes[2]["reason"], "nix_failed");
    assert_eq!(nodes[2]["detail"], "error: not valid");
}

#[test]
fn clearing_keeps_a_running_review() {
    let mut model = FleetModel::default();
    ready(&mut model);
    running(&mut model);

    model.clear_review();
    assert_eq!(model.review()["running"], true);

    model.handle(FleetMsg::Reviewed(Reviewed {
        outcome: Outcome::Cancelled,
        nodes: BTreeMap::new(),
        checks: BTreeMap::new(),
    }));
    model.clear_review();

    assert_eq!(model.review()["outcome"], "");
}

/// A review needs the hub's operation slot and a flake on disk, which a bare model has not.
#[test]
fn a_review_without_a_flake_says_why() {
    let mut model = FleetModel::default();
    ready(&mut model);

    let refusal = model.review_deploy(json!(["alpha"]), json!({}), json!({}), false);

    assert_ne!(refusal, "");
    assert_eq!(model.review()["running"], false);
}

#[test]
fn a_failed_comparison_on_the_node_says_why() {
    let why = NotComparable::BuiltElsewhere(Some("nix: command not found".to_owned()));
    let shown = node_json(
        "beta",
        &Review::NotComparable(why),
        Some(&NodeProgress::Done),
        &json!({}),
    );

    assert_eq!(shown["result"], "not_comparable");
    assert_eq!(shown["reason"], "built_elsewhere");
    assert_eq!(shown["detail"], "nix: command not found");
}

#[test]
fn no_review_while_the_hive_is_read_again() {
    let mut model = FleetModel::default();
    ready(&mut model);
    model.handle(FleetMsg::Reset(Reload::SameFlake));

    let refused = model.review_deploy(json!(["alpha"]), json!({}), json!({}), false);

    assert!(refused.starts_with("The hive is being read"), "{refused}");
    assert_eq!(model.review()["running"], false);
}

#[test]
fn the_checks_of_a_node_name_what_goes_down_with_it() {
    let shown = checks_json(Some(&NodeChecks {
        findings: vec![Finding::StoreFull(Space { need: 9, free: 4 })],
        units: UnitCheck::Changes(UnitChanges::from_lines([
            "would restart the following units: container@web.service, sshd.service",
        ])),
    }));

    assert_eq!(
        shown["findings"],
        json!([{ "kind": "store_full", "need": 9_u64, "free": 4_u64 }])
    );
    assert_eq!(shown["units"]["containers"], json!(["web"]));
    assert_eq!(shown["units"]["connection"], json!(["sshd.service"]));
    assert_eq!(checks_json(None)["units"]["state"], "not_asked");
}
