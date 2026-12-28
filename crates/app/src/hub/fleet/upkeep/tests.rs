use std::time::Instant;

use super::*;
use crate::hub::test_support::{Told, cancelling_hub, console_lines, fixture, remembering_stub};

const QUICK: Patience = Patience {
    boot: Duration::from_secs(1),
    retry: Duration::from_millis(10),
};

fn ran(hub: &Arc<Hub>, colmena: &Colmena, nodes: &[&str], chore: Chore) -> (Outcome, ChoreStates) {
    let told = Told::default();
    let report = told.report();
    let exclusive = Exclusive::detached(hub);
    let dir = fixture();
    let mut upkeep = Upkeep::new(&exclusive, colmena, &dir, &report);
    upkeep.patience = QUICK;

    let outcome = upkeep.run(&UpkeepRequest {
        nodes: nodes.iter().map(|name| name.parse().unwrap()).collect(),
        chore,
    });

    let states = told
        .take()
        .into_iter()
        .rev()
        .find_map(|message| {
            if let FleetMsg::Upkeep(states) = message {
                Some(states)
            } else {
                None
            }
        })
        .unwrap();

    (outcome, states)
}

#[test]
fn garbage_collection_names_the_space_of_each_node() {
    let dir = tempfile::tempdir().unwrap();
    let hub = Arc::new(Hub::default());
    let (outcome, states) = ran(
        &hub,
        &remembering_stub(dir.path()),
        &["alpha", "beta"],
        Chore::Collect { keep_days: 30 },
    );

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(
        states["alpha"],
        ChoreState::Done(Some("812.40 MiB".to_owned()))
    );
    assert!(matches!(&states["beta"], ChoreState::Failed(why) if why.contains("timed out")));
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.contains("812.40 MiB freed"))
    );
}

#[test]
fn a_restarted_node_is_done_once_it_runs_another_boot() {
    let dir = tempfile::tempdir().unwrap();
    let (outcome, states) = ran(
        &Arc::new(Hub::default()),
        &remembering_stub(dir.path()),
        &["alpha"],
        Chore::Restart { at_once: 1 },
    );

    assert_eq!(states["alpha"], ChoreState::Done(None));
    assert_eq!(outcome, Outcome::Succeeded);
}

/// beta comes first and does not answer, so alpha stays up.
#[test]
fn a_node_without_an_answer_stops_the_next_group() {
    let dir = tempfile::tempdir().unwrap();
    let (outcome, states) = ran(
        &Arc::new(Hub::default()),
        &remembering_stub(dir.path()),
        &["beta", "alpha"],
        Chore::Restart { at_once: 1 },
    );

    assert_eq!(outcome, Outcome::Failed);
    assert!(matches!(states["beta"], ChoreState::Failed(_)));
    assert_eq!(states["alpha"], ChoreState::NotStarted);
    assert!(!dir.path().join("alpha-boot").exists());
}

#[test]
fn a_group_with_an_offline_node_does_not_restart_at_all() {
    let dir = tempfile::tempdir().unwrap();
    let (_outcome, states) = ran(
        &Arc::new(Hub::default()),
        &remembering_stub(dir.path()),
        &["alpha", "beta"],
        Chore::Restart { at_once: 2 },
    );

    assert_eq!(states["alpha"], ChoreState::NotStarted);
    assert!(!dir.path().join("alpha-boot").exists());
}

/// The plain stub names the same boot before and after.
#[test]
fn a_node_that_keeps_its_boot_did_not_come_back() {
    let (outcome, states) = ran(
        &Arc::new(Hub::default()),
        &crate::hub::test_support::stub(),
        &["alpha"],
        Chore::Restart { at_once: 1 },
    );

    assert_eq!(outcome, Outcome::Failed);
    assert!(
        matches!(&states["alpha"], ChoreState::Failed(why) if why.contains("did not come back"))
    );
}

#[test]
fn a_cancelled_run_restarts_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let hub = cancelling_hub();
    let exclusive = Exclusive::detached(&hub);
    exclusive.request_cancel();

    let told = Told::default();
    let report = told.report();
    let colmena = remembering_stub(dir.path());
    let folder = fixture();
    let outcome = Upkeep::new(&exclusive, &colmena, &folder, &report).run(&UpkeepRequest {
        nodes: vec!["alpha".parse().unwrap()],
        chore: Chore::Restart { at_once: 1 },
    });

    assert_eq!(outcome, Outcome::Cancelled);
    assert!(!dir.path().join("alpha-boot").exists());
}

#[test]
fn a_new_node_is_waited_for_until_it_answers() {
    let dir = tempfile::tempdir().unwrap();
    let hub = Arc::new(Hub::default());
    let exclusive = Exclusive::detached(&hub);
    let told = Told::default();
    let report = told.report();
    let colmena = remembering_stub(dir.path());
    let folder = fixture();
    let mut upkeep = Upkeep::new(&exclusive, &colmena, &folder, &report);

    // A busy machine needs more than a second to start the stub.
    upkeep.patience = Patience {
        boot: Duration::from_mins(1),
        ..QUICK
    };

    let started = Instant::now();
    upkeep.wait_for_first_boot(&"alpha".parse().unwrap());
    assert!(
        started.elapsed() < upkeep.patience.boot,
        "the wait for alpha went on after its answer"
    );

    upkeep.patience = QUICK;
    let asked = Instant::now();
    upkeep.wait_for_first_boot(&"beta".parse().unwrap());
    assert!(asked.elapsed() >= QUICK.boot, "beta never answers");
}
