use std::collections::BTreeMap;

use drakeflake_fleet::{
    Health, NodeProgress, Reach, RollbackEnd, RollbackGoal, RollbackRecord, Unhealthy,
};
use serde_json::{Value, json};

use super::super::tests::{ready, status};
use super::*;
use crate::hub::Outcome;
use crate::hub::fleet::{
    BootstrapEnd, Bootstrapped, FleetMsg, HealthReport, NodeRecords, RolledBack,
};

const RUNNING: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test";
const BOOT_DEFAULT: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";

fn record(goal: RollbackGoal) -> RollbackRecord {
    RollbackRecord {
        running: RUNNING.parse().unwrap(),
        boot_default: BOOT_DEFAULT.parse().unwrap(),
        goal,
        recorded_at: 1_766_300_000,
        written_by: WrittenBy::LastDeploy,
    }
}

fn recorded() -> FleetModel {
    let mut model = FleetModel::default();
    ready(&mut model);

    let records: NodeRecords = [
        ("alpha".to_owned(), record(RollbackGoal::Boot)),
        ("gamma".to_owned(), record(RollbackGoal::Switch)),
    ]
    .into_iter()
    .collect();

    model.handle(FleetMsg::Records(records));
    model
}

fn row(model: &FleetModel, name: &str) -> Value {
    let rows = model.nodes();
    rows.as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == name)
        .cloned()
        .unwrap()
}

fn unhealthy_alpha(model: &mut FleetModel) {
    let mut nodes = BTreeMap::new();
    nodes.insert(
        "alpha".to_owned(),
        Health::Unhealthy(vec![
            Unhealthy::OtherSystem(Some(BOOT_DEFAULT.parse().unwrap())),
            Unhealthy::NewFailedUnits(vec!["nginx.service".parse().unwrap()]),
        ]),
    );
    model.handle(FleetMsg::Health(HealthReport {
        nodes,
        unrecorded: vec!["gamma".to_owned()],
    }));
}

#[test]
fn a_record_offers_the_roll_back_with_its_target() {
    let model = recorded();

    assert_eq!(
        row(&model, "alpha")["rollback"],
        json!({ "target": BOOT_DEFAULT, "goal": "boot", "recorded_at": 1_766_300_000_i64, "earlier": false })
    );
}

#[test]
fn this_machine_is_never_offered_a_roll_back() {
    let model = recorded();

    assert_eq!(row(&model, "gamma")["rollback"], Value::Null);
}

#[test]
fn the_health_report_marks_rows_with_their_reasons() {
    let mut model = recorded();
    unhealthy_alpha(&mut model);

    let alpha = row(&model, "alpha");
    assert_eq!(alpha["health"], "unhealthy");
    assert_eq!(
        alpha["health_reasons"],
        json!([
            { "reason": "other_system", "detail": BOOT_DEFAULT },
            { "reason": "new_failed_units", "detail": "nginx.service" },
        ])
    );
    assert_eq!(alpha["unrecorded"], false);
    assert_eq!(row(&model, "gamma")["unrecorded"], true);
    assert_eq!(row(&model, "gamma")["health"], "");
}

#[test]
fn a_roll_back_without_a_record_or_node_is_refused() {
    let mut model = FleetModel::default();
    ready(&mut model);

    assert_eq!(
        model.roll_back("alpha".to_owned(), BOOT_DEFAULT.to_owned()),
        "alpha has no roll back record from a deploy of this app, so it cannot be rolled back from here."
    );
    assert_eq!(
        model.roll_back("omega".to_owned(), BOOT_DEFAULT.to_owned()),
        "There is no node omega in the hive."
    );

    let mut with_record = recorded();
    assert_eq!(
        with_record.roll_back("alpha".to_owned(), "not a path".to_owned()),
        "alpha cannot be rolled back to not a path."
    );
    assert_eq!(with_record.rollback()["running"], false);
}

#[test]
fn no_roll_back_starts_while_a_deploy_runs() {
    let mut model = recorded();
    model.deploying = true;

    assert_eq!(
        model.roll_back("alpha".to_owned(), BOOT_DEFAULT.to_owned()),
        "Another fleet operation is still running."
    );
}

#[test]
fn no_roll_back_while_the_hive_is_read_again() {
    let mut model = recorded();
    model.reload();

    assert!(model.loading());
    let refused = model.roll_back("alpha".to_owned(), BOOT_DEFAULT.to_owned());

    assert!(refused.starts_with("The hive is being read"), "{refused}");
    assert_eq!(model.rollback()["running"], false);
}

#[test]
fn the_hub_refusal_reaches_qml() {
    let mut model = recorded();

    assert_eq!(
        model.roll_back("alpha".to_owned(), BOOT_DEFAULT.to_owned()),
        "No system is selected yet"
    );
    assert_eq!(model.rollback()["running"], false);
}

#[test]
fn every_end_has_its_word() {
    let ends = [
        (RolledBack::Ended(RollbackEnd::Succeeded), "succeeded", ""),
        (
            RolledBack::Ended(RollbackEnd::SystemGone),
            "system_gone",
            "",
        ),
        (
            RolledBack::Ended(RollbackEnd::Unreachable),
            "unreachable",
            "",
        ),
        (
            RolledBack::Ended(RollbackEnd::Failed(Some("code: 4".to_owned()))),
            "failed",
            "code: 4",
        ),
        (RolledBack::Cancelled, "cancelled", ""),
        (
            RolledBack::NotRun("colmena is not installed.".to_owned()),
            "not_run",
            "colmena is not installed.",
        ),
    ];

    for (result, word, detail) in ends {
        let mut model = recorded();
        model.handle(FleetMsg::RolledBack {
            node: "alpha".to_owned(),
            result,
        });

        assert_eq!(
            model.rollback(),
            json!({ "node": "alpha", "running": false, "result": word, "detail": detail })
        );
    }
}

#[test]
fn a_succeeded_roll_back_clears_what_the_deploy_left() {
    let mut model = recorded();
    unhealthy_alpha(&mut model);
    model.handle(FleetMsg::Progress(BTreeMap::from([(
        "alpha".to_owned(),
        NodeProgress::Failed(None),
    )])));

    model.handle(FleetMsg::RolledBack {
        node: "alpha".to_owned(),
        result: RolledBack::Ended(RollbackEnd::SystemGone),
    });
    assert_eq!(row(&model, "alpha")["health"], "unhealthy");
    assert_eq!(row(&model, "alpha")["deploy"], "failed");

    model.handle(FleetMsg::RolledBack {
        node: "alpha".to_owned(),
        result: RolledBack::Ended(RollbackEnd::Succeeded),
    });
    assert_eq!(row(&model, "alpha")["health"], "");
    assert_eq!(row(&model, "alpha")["deploy"], "");
}

#[test]
fn a_record_that_outlived_a_later_deploy_says_so() {
    let mut model = FleetModel::default();
    ready(&mut model);
    model.handle(FleetMsg::Records(NodeRecords::from([(
        "alpha".to_owned(),
        RollbackRecord {
            written_by: WrittenBy::EarlierDeploy,
            ..record(RollbackGoal::Switch)
        },
    )])));

    assert_eq!(row(&model, "alpha")["rollback"]["earlier"], json!(true));
}

#[test]
fn an_install_drops_the_record_and_the_health_mark_of_its_node() {
    for (replaced, kept) in [(true, false), (false, true)] {
        let mut model = recorded();
        model.handle(FleetMsg::Health(HealthReport {
            nodes: BTreeMap::from([(
                "alpha".to_owned(),
                Health::Unhealthy(vec![Unhealthy::Offline]),
            )]),
            unrecorded: vec!["alpha".to_owned()],
        }));

        model.handle(FleetMsg::Bootstrapped(Bootstrapped {
            flake: model.flake_dir.clone(),
            node: "alpha".to_owned(),
            end: BootstrapEnd::Ran {
                outcome: Outcome::Succeeded,
                wiped: true,
                replaced,
                hardware: None,
            },
        }));

        let alpha = row(&model, "alpha");
        assert_eq!(alpha["rollback"].is_object(), kept);
        assert_eq!(alpha["health"] == "unhealthy", kept);
        assert_eq!(alpha["unrecorded"], kept);
        assert!(model.records.contains_key("gamma"));
    }
}

#[test]
fn a_cancelled_install_forgets_what_the_row_knew() {
    let mut model = recorded();
    model.handle(status(vec![("alpha", Reach::Offline(None))], None));
    assert_eq!(row(&model, "alpha")["reach"], "offline");

    model.handle(FleetMsg::Bootstrapped(Bootstrapped {
        flake: model.flake_dir.clone(),
        node: "alpha".to_owned(),
        end: BootstrapEnd::Ran {
            outcome: Outcome::Cancelled,
            wiped: false,
            replaced: false,
            hardware: None,
        },
    }));

    assert_eq!(model.bootstrap_json()["wiped"], false);
    assert_eq!(row(&model, "alpha")["reach"], "unchecked");
}
