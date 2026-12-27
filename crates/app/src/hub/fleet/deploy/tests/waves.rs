//! A deploy in waves and with the safety timer.

use core::time::Duration;

use drakeflake_fleet::Health;

use super::super::timer::{Timers, spread};
use super::flow::earlier_record;
use super::*;
use crate::hub::fleet::records::flake_key;
use crate::hub::test_support::remembering_stub;

const WENT_BACK: &str = "not healthy, so the node went back to its previous system";

fn deployed(
    colmena: &Colmena,
    asked: &[&str],
    options: &DeployOptions,
) -> (Arc<Hub>, Outcome, NodeStates, HealthReport) {
    deployed_on(&Arc::new(Hub::default()), colmena, asked, options, None)
}

pub fn deployed_on(
    hub: &Arc<Hub>,
    colmena: &Colmena,
    asked: &[&str],
    options: &DeployOptions,
    records: Option<&RecordFile>,
) -> (Arc<Hub>, Outcome, NodeStates, HealthReport) {
    let runs = drakeflake_fleet::apply_runs(&placed(asked, &[], options), options).unwrap();
    let nodes: Vec<NodeName> = runs.iter().flat_map(|each| each.nodes.clone()).collect();
    let deploy = Deploy {
        dir: &fixture(),
        nodes: &nodes,
        runs: &runs,
        records,
        hive_on_node: &BTreeSet::new(),
    };

    let told = Told::default();
    let outcome = Exclusive::detached(hub).deploy_with(colmena, &deploy, &told.report());
    let messages = told.take();
    let health = messages
        .iter()
        .find_map(|message| {
            if let FleetMsg::Health(report) = message {
                Some(report.clone())
            } else {
                None
            }
        })
        .unwrap();

    (
        Arc::clone(hub),
        outcome,
        progress_of(messages).pop().unwrap(),
        health,
    )
}

fn guarded() -> DeployOptions {
    DeployOptions {
        safety_timer: true,
        ..DeployOptions::default()
    }
}

#[test]
fn a_healthy_node_keeps_the_new_system() {
    let dir = tempfile::tempdir().unwrap();
    let colmena = remembering_stub(dir.path());
    let (hub, outcome, states, health) = deployed(&colmena, &["alpha"], &guarded());
    let lines = console_lines(&hub);
    let line = |part: &str| lines.iter().position(|line| line.contains(part));

    assert_eq!(outcome, Outcome::Succeeded, "{lines:#?}");
    assert_eq!(states["alpha"], NodeProgress::Done);
    assert_eq!(health.nodes["alpha"], Health::Healthy);
    assert!(dir.path().join("alpha-system").exists());

    let steps = [
        "--no-keys --on alpha dry-activate",
        "--on alpha upload-keys",
        "activating alpha with a safety timer",
        "alpha | setting up /etc...",
        "alpha is healthy",
    ]
    .map(line);

    assert!(steps.iter().all(Option::is_some), "{lines:#?}");
    assert!(steps.is_sorted(), "{lines:#?}");
}

/// A node without a verdict goes back, so a new load must not end the check of a timer.
#[test]
fn a_new_load_does_not_send_a_healthy_node_back() {
    let dir = tempfile::tempdir().unwrap();
    let hub = Arc::new(Hub::default());
    hub.session().cancel_load();

    let colmena = remembering_stub(dir.path());
    let (_hub, outcome, states, health) = deployed_on(&hub, &colmena, &["alpha"], &guarded(), None);

    assert_eq!(outcome, Outcome::Succeeded, "{:#?}", console_lines(&hub));
    assert_eq!(states["alpha"], NodeProgress::Done);
    assert_eq!(health.nodes["alpha"], Health::Healthy);
}

#[test]
fn a_cancel_while_the_timers_start_is_no_failed_deploy() {
    let hub = Arc::new(Hub::default());
    let run = Exclusive::detached(&hub);
    let nodes = names(&["alpha"]);
    let options = DeployOptions {
        upload_keys: false,
        ..guarded()
    };

    let wave = Deploy {
        dir: &fixture(),
        nodes: &nodes,
        runs: &drakeflake_fleet::apply_runs(&placed(&["alpha"], &[], &options), &options).unwrap(),
        records: None,
        hive_on_node: &BTreeSet::new(),
    };

    let mut applied = Applied::waiting(&nodes);
    let report: Report = Arc::new(|_| {});
    run.request_cancel();
    let colmena = stub();
    let timers = Timers::start(&run, &colmena, &wave, &mut applied, &report);
    timers.settle(&HealthReport::default(), &mut applied);
    let lines = console_lines(&hub);

    assert_eq!(applied.outcome, Outcome::Cancelled);
    assert_eq!(applied.states["alpha"], NodeProgress::Stopped);
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.contains("goes back to the previous one"))
            .count(),
        1,
        "{lines:#?}"
    );
}

#[test]
fn a_node_whose_keys_failed_counts_as_untouched() {
    let hub = Arc::new(Hub::default());
    let run = Exclusive::detached(&hub);
    let nodes = names(&["alpha"]);
    let options = guarded();
    let wave = Deploy {
        dir: &fixture(),
        nodes: &nodes,
        runs: &drakeflake_fleet::apply_runs(&placed(&["alpha"], &[], &options), &options).unwrap(),
        records: None,
        hive_on_node: &BTreeSet::new(),
    };

    let mut applied = Applied::waiting(&nodes);
    applied.outcome = Outcome::Failed;
    applied
        .states
        .insert("alpha".to_owned(), NodeProgress::Failed(None));

    let report: Report = Arc::new(|_| {});
    Timers::start(&run, &stub(), &wave, &mut applied, &report);

    assert_eq!(applied.states["alpha"], NodeProgress::Failed(None));
    assert!(applied.untouched.contains("alpha"));
}

#[test]
fn a_large_wave_waits_for_each_group_of_starts() {
    assert_eq!(spread(1), Duration::ZERO);
    assert_eq!(spread(4), Duration::from_mins(2));
    assert_eq!(spread(20), Duration::from_mins(10));
}

/// The plain stub activates nothing, so alpha still runs its old system afterwards.
#[test]
fn an_unhealthy_node_goes_back_and_the_deploy_failed() {
    let (_hub, outcome, states, health) = deployed(&stub(), &["alpha"], &guarded());

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(
        states["alpha"],
        NodeProgress::Failed(Some(WENT_BACK.to_owned()))
    );
    assert!(matches!(health.nodes["alpha"], Health::Unhealthy(_)));
}

#[test]
fn a_node_that_went_back_keeps_its_earlier_roll_back_record() {
    let dir = tempfile::tempdir().unwrap();
    let file = RecordFile::at(dir.path().join("rollback.json"));
    let flake = flake_key(&fixture());

    for before in [Some(earlier_record()), None] {
        file.update(&flake, |stored| stored.set(&flake, "alpha", before.clone()))
            .unwrap();

        let hub = Arc::new(Hub::default());
        let (_hub, outcome, _states, _health) =
            deployed_on(&hub, &stub(), &["alpha"], &guarded(), Some(&file));

        assert_eq!(outcome, Outcome::Failed);
        assert_eq!(file.of_flake(&flake).get("alpha"), before.as_ref());
    }
}

#[test]
fn no_node_is_activated_when_another_of_its_wave_failed() {
    let dir = tempfile::tempdir().unwrap();
    let colmena = remembering_stub(dir.path());
    let (_hub, outcome, states, health) = deployed(&colmena, &["alpha", "beta"], &guarded());

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(
        states["alpha"],
        NodeProgress::NotStarted(Skipped::NotActivated)
    );
    assert!(matches!(states["beta"], NodeProgress::Failed(_)));
    assert!(health.nodes.is_empty());
    assert!(!dir.path().join("alpha-system").exists());
}

/// The stub's switch leaves alpha on another system than the one it built.
#[test]
fn an_unhealthy_wave_stops_the_next_one() {
    let options = DeployOptions {
        canary: vec!["alpha".to_owned()],
        ..DeployOptions::default()
    };

    let (hub, outcome, states, _health) = deployed(&stub(), &["alpha", "beta"], &options);
    let lines = console_lines(&hub);

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(states["alpha"], NodeProgress::Done);
    assert_eq!(
        states["beta"],
        NodeProgress::NotStarted(Skipped::UnhealthyWave)
    );
    assert!(
        lines
            .iter()
            .any(|line| line.ends_with("is not healthy. Not started: beta.")),
        "{lines:#?}"
    );
}

#[test]
fn a_healthy_wave_starts_the_next_one() {
    let options = DeployOptions {
        goal: Goal::Test,
        wave_size: 1,
        ..DeployOptions::default()
    };

    let (_hub, outcome, states, health) = deployed(&stub(), &["alpha", "beta"], &options);

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(states["alpha"], NodeProgress::Done);
    assert!(matches!(states["beta"], NodeProgress::Failed(_)));
    assert_eq!(health.nodes.keys().collect::<Vec<_>>(), ["alpha"]);
}
