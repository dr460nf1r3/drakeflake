use drakeflake_fleet::{RollbackGoal, WrittenBy};

use super::*;
use crate::hub::test_support::{
    Told, cancelling_hub, console_lines, fixture, hub_with, local_target, stub,
    system_until_finished,
};

const RUNNING: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test";
const BOOT_DEFAULT: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";
/// A system the stub's alpha no longer has.
const GONE: &str = "/nix/store/4c7lggagsgzn3d3rsyzq3sgin5qkl3hj-nixos-system-alpha-old";

fn alpha() -> NodeName {
    "alpha".parse().unwrap()
}

fn record(running: &str, goal: RollbackGoal) -> RollbackRecord {
    RollbackRecord {
        running: running.parse().unwrap(),
        boot_default: BOOT_DEFAULT.parse().unwrap(),
        goal,
        recorded_at: 1_797_000_000,
        written_by: WrittenBy::LastDeploy,
    }
}

fn store(file: &RecordFile, record: RollbackRecord) {
    let flake = flake_key(&fixture());
    file.update(&flake, |records| records.insert(&flake, &alpha(), record))
        .unwrap();
}

/// Runs the roll back of alpha with the stub and returns what the page was told.
fn rolled(record: RollbackRecord) -> (Arc<Hub>, RecordFile, Outcome, Vec<FleetMsg>) {
    let hub = Arc::new(Hub::default());
    let file = RecordFile::for_hub(hub.caches()).unwrap();
    store(&file, record.clone());

    let job = RollBack {
        dir: fixture(),
        node: alpha(),
        record,
        file: file.clone(),
    };

    let told = Told::default();
    let report = told.report();

    let outcome = Exclusive::detached(&hub).roll_back_with(&stub(), &job, &report);
    let messages = told.take();

    (hub, file, outcome, messages)
}

fn result_of(messages: &[FleetMsg]) -> RolledBack {
    messages
        .iter()
        .find_map(|message| {
            if let FleetMsg::RolledBack { node, result } = message
                && node == "alpha"
            {
                Some(result.clone())
            } else {
                None
            }
        })
        .unwrap()
}

fn request(target: &str) -> RollbackRequest {
    RollbackRequest {
        node: alpha(),
        target: target.parse().unwrap(),
    }
}

#[test]
fn a_switch_sends_the_recorded_system_and_clears_the_record() {
    let (hub, file, outcome, messages) = rolled(record(RUNNING, RollbackGoal::Switch));
    let lines = console_lines(&hub);

    assert_eq!(outcome, Outcome::Succeeded);
    assert_eq!(
        result_of(&messages),
        RolledBack::Ended(RollbackEnd::Succeeded)
    );
    assert!(
        lines
            .iter()
            .any(|line| line.ends_with(&format!("' 'drakeflake' '{RUNNING}' 'switch'"))),
        "{lines:?}"
    );
    assert_eq!(
        file.read().unwrap(),
        drakeflake_fleet::RollbackRecords::default()
    );
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, FleetMsg::Records(left) if left.is_empty()))
    );
    assert!(
        messages
            .iter()
            .any(|message| matches!(message, FleetMsg::Status(_)))
    );
}

#[test]
fn a_boot_record_goes_back_to_the_boot_default() {
    let (hub, _file, outcome, _messages) = rolled(record(RUNNING, RollbackGoal::Boot));

    assert_eq!(outcome, Outcome::Succeeded);
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.ends_with(&format!("' 'drakeflake' '{BOOT_DEFAULT}' 'boot'"))),
        "{:?}",
        console_lines(&hub)
    );
}

#[test]
fn a_system_that_is_gone_from_the_node_keeps_the_record() {
    let (_hub, file, outcome, messages) = rolled(record(GONE, RollbackGoal::Test));

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(
        result_of(&messages),
        RolledBack::Ended(RollbackEnd::SystemGone)
    );
    assert!(
        file.read()
            .unwrap()
            .get(&flake_key(&fixture()), "alpha")
            .is_some()
    );
}

#[test]
fn a_node_without_a_record_is_refused() {
    let (hub, why) = refused_inside(request(RUNNING), None);

    assert_eq!(
        why,
        "There is no roll back record for alpha. DrakeFlake rolls back only a node that it deployed itself."
    );
    assert!(console_lines(&hub).iter().any(|line| line.contains(&why)));
}

#[test]
fn a_record_that_changed_since_the_sheet_opened_is_refused() {
    let (_hub, why) = refused_inside(
        request(BOOT_DEFAULT),
        Some(record(RUNNING, RollbackGoal::Switch)),
    );

    assert!(why.contains("changed"), "{why}");
}

/// Starts a roll back that the operation refuses, and returns why the page says it did not run.
fn refused_inside(asked: RollbackRequest, stored: Option<RollbackRecord>) -> (Arc<Hub>, String) {
    let hub = hub_with(Some(local_target(&fixture())));

    if let Some(record) = stored {
        store(&RecordFile::for_hub(hub.caches()).unwrap(), record);
    }

    roll_back(&hub, asked).unwrap();
    system_until_finished(&hub);

    let RolledBack::NotRun(why) = result_of(&hub.mail().fleet.take()) else {
        panic!("the roll back ran");
    };

    (hub, why)
}

#[test]
fn a_roll_back_needs_a_loaded_local_flake() {
    assert!(matches!(
        roll_back(&hub_with(None), request(RUNNING)),
        Err(HubError::NoTarget)
    ));
}

/// Runs `step` for alpha on `hub` and returns its outcome and what the page was told.
fn stepped(
    hub: &Arc<Hub>,
    step: impl FnOnce(&Exclusive, &RollBack, &Report) -> Outcome,
) -> (Outcome, Vec<FleetMsg>) {
    let job = RollBack {
        dir: fixture(),
        node: alpha(),
        record: record(RUNNING, RollbackGoal::Switch),
        file: RecordFile::for_hub(hub.caches()).unwrap(),
    };

    let told = Told::default();
    let report = told.report();
    let run = Exclusive::detached(hub);
    run.request_cancel();

    let outcome = step(&run, &job, &report);
    let messages = told.take();

    (outcome, messages)
}

#[test]
fn a_cancel_while_colmena_is_located_is_no_failure() {
    let hub = cancelling_hub();

    let (outcome, messages) = stepped(&hub, Exclusive::roll_back);

    assert_eq!(outcome, Outcome::Cancelled);
    assert_eq!(result_of(&messages), RolledBack::Cancelled);
}

#[test]
fn a_cancel_before_colmena_starts_runs_nothing() {
    let hub = Arc::new(Hub::default());

    let (outcome, messages) = stepped(&hub, |run, job, report| {
        run.roll_back_with(&stub(), job, report)
    });

    assert_eq!(outcome, Outcome::Cancelled);
    assert_eq!(result_of(&messages), RolledBack::Cancelled);
    assert!(
        console_lines(&hub)
            .iter()
            .all(|line| !line.starts_with("$ ")),
        "colmena was started"
    );
}

/// The `Failed:` line comes last, after everything the activation printed.
#[test]
fn a_long_run_keeps_its_last_lines() {
    let mut lines = VecDeque::new();

    for number in 0..=MAX_LINES {
        keep_line(&mut lines, &number.to_string());
    }

    assert_eq!(lines.len(), MAX_LINES);
    assert_eq!(lines.front().map(String::as_str), Some("1"));
    assert_eq!(lines.back(), Some(&MAX_LINES.to_string()));
}

fn run_on(hub: &Arc<Hub>, colmena: &Colmena) -> Vec<FleetMsg> {
    let job = RollBack {
        dir: fixture(),
        node: alpha(),
        record: record(RUNNING, RollbackGoal::Switch),
        file: RecordFile::for_hub(hub.caches()).unwrap(),
    };

    let told = Told::default();
    let report = told.report();

    Exclusive::detached(hub).roll_back_with(colmena, &job, &report);
    told.take()
}

#[test]
fn a_check_stopped_by_a_new_load_shows_no_problem() {
    let hub = Arc::new(Hub::default());
    hub.session().cancel_load();

    let messages = run_on(&hub, &stub());
    let marks: Vec<&Vec<String>> = messages
        .iter()
        .filter_map(|message| {
            if let FleetMsg::Checking(names) = message {
                Some(names)
            } else {
                None
            }
        })
        .collect();

    assert_eq!(marks, [&vec!["alpha".to_owned()], &Vec::new()]);
    assert!(
        !messages
            .iter()
            .any(|message| matches!(message, FleetMsg::Status(_)))
    );
}

#[test]
fn a_failed_check_after_the_roll_back_is_on_the_console() {
    let hub = Arc::new(Hub::default());

    run_on(&hub, &Colmena::new(fixture().join("stub/absent")));
    let lines = console_lines(&hub);

    assert!(
        lines
            .iter()
            .any(|line| line.contains("the status check after the roll back failed")),
        "{lines:#?}"
    );
}
