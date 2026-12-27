//! How the health check after a deploy ends when it cannot finish.

use super::*;

/// The shortest wait the settings allow, so a check that keeps asking ends soon.
fn short_wait(hub: &Hub) {
    hub.session().set_fleet_settings(drakeflake_config::Fleet {
        health_timeout: 10,
        ..drakeflake_config::Fleet::default()
    });
}

fn unrecorded_test_deploy(hub: &Arc<Hub>) -> (Outcome, Vec<FleetMsg>) {
    run_on(
        hub,
        &Run {
            nodes: &["alpha"],
            own: &[],
            goal: Goal::Test,
            records: None,
            part: Part::Whole,
        },
    )
}

#[test]
fn a_new_load_stops_the_health_check_without_a_verdict() {
    let hub = Arc::new(Hub::default());
    short_wait(&hub);
    hub.session().cancel_load();

    let (outcome, messages) = unrecorded_test_deploy(&hub);
    let lines = console_lines(&hub);

    assert_eq!(outcome, Outcome::Succeeded);
    assert!(
        lines.iter().any(|line| line
            .contains("the health check of alpha stopped, because the flake was loaded again")),
        "{lines:#?}"
    );
    assert!(
        !lines.iter().any(|line| line.contains("is not healthy")
            || line.contains("status check after the deploy failed")),
        "{lines:#?}"
    );
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, FleetMsg::Health(report) if report.nodes.is_empty()))
    );
}

#[test]
fn a_cancelled_run_waits_for_no_node() {
    let hub = Arc::new(Hub::default());
    let run = Exclusive::detached(&hub);
    let nodes = names(&["alpha"]);
    let deploy = Deploy {
        dir: &fixture(),
        nodes: &nodes,
        runs: &drakeflake_fleet::apply_runs(
            &placed(&["alpha"], &[], &DeployOptions::default()),
            &DeployOptions::default(),
        )
        .unwrap(),
        records: None,
        hive_on_node: &BTreeSet::new(),
    };

    let applied = Applied {
        outcome: Outcome::Succeeded,
        states: NodeStates::from([("alpha".to_owned(), NodeProgress::Done)]),
        built: BTreeMap::new(),
        units: BTreeMap::new(),
        untouched: BTreeSet::new(),
    };

    let ran = after::Ran {
        before: &Before::default(),
        applied: &applied,
    };

    let report: Report = Arc::new(|_| {});

    run.request_cancel();
    let offline = Colmena::new(fixture().join("stub/absent"));
    let health = run.check_after(&offline, &deploy, &ran, &report);
    let lines = console_lines(&hub);

    assert!(health.nodes.is_empty(), "{health:?}");
    assert!(
        lines.iter().any(|line| line
            .contains("the health check of alpha stopped, because the run was cancelled")),
        "{lines:#?}"
    );
}

/// A cancelled check says nothing about the nodes, so none is reported as unreadable.
#[test]
fn a_cancel_during_the_check_before_deploys_and_records_nothing() {
    let hub = cancelling_hub();
    let run = Exclusive::detached(&hub);
    let nodes = names(&["alpha"]);
    let runs = drakeflake_fleet::apply_runs(
        &placed(&["alpha"], &[], &DeployOptions::default()),
        &DeployOptions::default(),
    )
    .unwrap();

    let deploy = Deploy {
        dir: &fixture(),
        nodes: &nodes,
        runs: &runs,
        records: None,
        hive_on_node: &BTreeSet::new(),
    };

    run.request_cancel();
    let report: Report = Arc::new(|_| {});
    let outcome = run.deploy_with(&stub(), &deploy, &report);
    let lines = console_lines(&hub);

    assert_eq!(outcome, Outcome::Cancelled);
    assert_eq!(lines.len(), 1, "{lines:#?}");
    assert!(
        lines[0].contains("cancelled before it started"),
        "{lines:#?}"
    );
}
