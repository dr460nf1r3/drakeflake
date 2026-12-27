//! The whole deploy with the stub: the record before, `colmena apply`, the health check after.

use drakeflake_fleet::{Health, RollbackGoal, RollbackRecord, Unhealthy, WrittenBy};

use super::super::super::records::flake_key;
use super::waves::deployed_on;
use super::*;
use crate::hub::test_support::remembering_stub;

const RUNNING: &str = "/nix/store/0c3hbbxrbyj0azqsyvmzrfhm4pjk2gil-nixos-system-alpha-test";
const BOOT_DEFAULT: &str = "/nix/store/1d4icczsczk1b0rszwn0sgin5qkl3hjm-nixos-system-alpha";

fn record_file() -> (tempfile::TempDir, RecordFile) {
    let dir = tempfile::tempdir().unwrap();
    let file = RecordFile::at(dir.path().join("fleet/rollback.json"));

    (dir, file)
}

fn whole(nodes: &[&str], goal: Goal, file: &RecordFile) -> (Arc<Hub>, Outcome, Vec<FleetMsg>) {
    run(&Run {
        nodes,
        own: &[],
        goal,
        records: Some(file),
        part: Part::Whole,
    })
}

fn health_of(messages: &[FleetMsg]) -> HealthReport {
    messages
        .iter()
        .find_map(|message| {
            if let FleetMsg::Health(report) = message {
                Some(report.clone())
            } else {
                None
            }
        })
        .unwrap()
}

fn position(messages: &[FleetMsg], wanted: impl Fn(&FleetMsg) -> bool) -> usize {
    messages.iter().position(wanted).unwrap()
}

#[test]
fn a_switch_records_what_alpha_ran_before_colmena_apply_starts() {
    let (_dir, file) = record_file();
    let (_hub, outcome, messages) = whole(&["alpha"], Goal::Switch, &file);

    let record = file
        .read()
        .unwrap()
        .get(&flake_key(&fixture()), "alpha")
        .cloned()
        .unwrap();

    assert_eq!(outcome, Outcome::Succeeded);
    assert_eq!(record.running.as_str(), RUNNING);
    assert_eq!(record.boot_default.as_str(), BOOT_DEFAULT);
    assert_eq!(record.goal, RollbackGoal::Switch);

    let recorded = position(&messages, |message| matches!(message, FleetMsg::Records(_)));
    let building = position(
        &messages,
        |message| matches!(message, FleetMsg::Progress(states) if states["alpha"] == NodeProgress::Building),
    );

    assert!(
        recorded < building,
        "the record came after colmena apply started"
    );
}

/// The stub's switch builds a system that alpha does not run afterwards.
#[test]
fn a_node_that_runs_another_system_after_a_switch_is_unhealthy() {
    let (_dir, file) = record_file();
    let (hub, _outcome, messages) = whole(&["alpha"], Goal::Switch, &file);

    assert_eq!(
        health_of(&messages).nodes["alpha"],
        Health::Unhealthy(vec![Unhealthy::OtherSystem(Some(RUNNING.parse().unwrap()))])
    );
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.contains("alpha is not healthy after the deploy")),
        "{:?}",
        console_lines(&hub)
    );
}

#[test]
fn a_test_deploy_of_the_running_system_is_healthy() {
    let (_dir, file) = record_file();
    let (_hub, outcome, messages) = whole(&["alpha"], Goal::Test, &file);
    let report = health_of(&messages);

    assert_eq!(outcome, Outcome::Succeeded);
    assert_eq!(report.nodes["alpha"], Health::Healthy);
    assert_eq!(report.unrecorded, Vec::<String>::new());
}

#[test]
fn an_offline_node_gets_no_record_and_the_page_learns_it() {
    let (_dir, file) = record_file();
    let (hub, outcome, messages) = whole(&["alpha", "beta"], Goal::Switch, &file);
    let report = health_of(&messages);
    let records = file.read().unwrap().of_flake(&flake_key(&fixture()));

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(report.unrecorded, ["beta"]);
    assert_eq!(records.keys().collect::<Vec<_>>(), ["alpha"]);
    assert!(
        !report.nodes.contains_key("beta"),
        "a failed deploy got a health check"
    );
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.contains("no roll back record for beta")),
        "{:?}",
        console_lines(&hub)
    );
}

#[test]
fn a_build_writes_no_record_and_checks_no_health() {
    let (dir, file) = record_file();
    let (_hub, outcome, messages) = whole(&["alpha"], Goal::Build, &file);

    assert_eq!(outcome, Outcome::Succeeded);
    assert!(health_of(&messages).nodes.is_empty());
    assert!(!dir.path().join("fleet/rollback.json").exists());
}

#[test]
fn a_record_file_that_cannot_be_read_stops_the_deploy_before_it_starts() {
    let (dir, file) = record_file();
    std::fs::create_dir_all(dir.path().join("fleet")).unwrap();
    std::fs::write(dir.path().join("fleet/rollback.json"), "not json").unwrap();

    let (hub, outcome, messages) = whole(&["alpha"], Goal::Switch, &file);

    assert_eq!(outcome, Outcome::Failed);
    assert!(
        progress_of(messages)
            .iter()
            .all(|states| states["alpha"] != NodeProgress::Building),
        "colmena apply ran"
    );
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.contains("the roll back record was not written")),
        "{:?}",
        console_lines(&hub)
    );
    assert_eq!(
        std::fs::read_to_string(dir.path().join("fleet/rollback.json")).unwrap(),
        "not json"
    );
}

#[test]
fn a_deploy_keeps_the_records_of_other_flakes() {
    let (_dir, file) = record_file();
    let other: NodeName = "alpha".parse().unwrap();
    file.update("/elsewhere", |records| {
        records.insert(
            "/elsewhere",
            &other,
            RollbackRecord {
                running: BOOT_DEFAULT.parse().unwrap(),
                boot_default: BOOT_DEFAULT.parse().unwrap(),
                goal: RollbackGoal::Boot,
                recorded_at: 1,
                written_by: WrittenBy::LastDeploy,
            },
        );
    })
    .unwrap();

    whole(&["alpha"], Goal::Test, &file);
    let records = file.read().unwrap();

    assert!(records.get("/elsewhere", "alpha").is_some());
    assert_eq!(
        records.get(&flake_key(&fixture()), "alpha").unwrap().goal,
        RollbackGoal::Test
    );
}

/// The rows show which nodes a check inside the deploy reads, before and after colmena apply.
#[test]
fn each_check_of_the_deploy_names_its_nodes_first() {
    let (_dir, file) = record_file();
    let (_hub, _outcome, messages) = whole(&["alpha"], Goal::Test, &file);

    let checks: Vec<(usize, &Vec<String>)> = messages
        .iter()
        .enumerate()
        .filter_map(|(at, message)| {
            if let FleetMsg::Checking(names) = message {
                Some((at, names))
            } else {
                None
            }
        })
        .collect();

    let statuses: Vec<usize> = messages
        .iter()
        .enumerate()
        .filter_map(|(at, message)| matches!(message, FleetMsg::Status(_)).then_some(at))
        .collect();

    assert_eq!(checks.len(), 2);
    assert_eq!(statuses.len(), 2);
    for ((check, names), status) in checks.into_iter().zip(statuses) {
        assert_eq!(names, &vec!["alpha".to_owned()]);
        assert!(check < status, "a status came before its check was named");
    }
}

/// A roll back to it skips the system the node ran in between, which the sheet has to say.
#[test]
fn the_record_of_a_node_that_does_not_answer_stays_as_an_earlier_one() {
    let (dir, file) = record_file();
    let flake = flake_key(&fixture());
    let nodes = names(&["alpha", "beta"]);
    file.update(&flake, |records| {
        for name in &nodes {
            records.insert(&flake, name, earlier_record());
        }
    })
    .unwrap();
    std::fs::write(dir.path().join("alpha-offline"), "").unwrap();

    // beta fails before its activation, so nothing ran in between.
    deployed_on(
        &Arc::new(Hub::default()),
        &remembering_stub(dir.path()),
        &["alpha", "beta"],
        &DeployOptions::default(),
        Some(&file),
    );
    let records = file.read().unwrap().of_flake(&flake);

    assert_eq!(records["alpha"].written_by, WrittenBy::EarlierDeploy);
    assert_eq!(records["alpha"].recorded_at, 1);
    assert_eq!(records["beta"], earlier_record());
}

pub fn earlier_record() -> RollbackRecord {
    RollbackRecord {
        running: BOOT_DEFAULT.parse().unwrap(),
        boot_default: BOOT_DEFAULT.parse().unwrap(),
        goal: RollbackGoal::Switch,
        recorded_at: 1,
        written_by: WrittenBy::LastDeploy,
    }
}
