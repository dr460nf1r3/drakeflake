//! A deploy in waves and with the safety timer.

use std::os::unix::fs::PermissionsExt as _;

use drakeflake_fleet::Health;

use super::*;

const WENT_BACK: &str = "not healthy, so the node went back to its previous system";

/// The stub with a folder of its own, where alpha remembers which system it runs.
fn remembering_stub(dir: &Path) -> Colmena {
    let program = dir.join("colmena");
    let script = format!(
        "#!/bin/sh\nDRAKEFLAKE_SELFTEST_DIR='{}' exec '{}' \"$@\"\n",
        dir.display(),
        fixture().join("stub/colmena").display()
    );

    std::fs::write(&program, script).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    Colmena::new(program)
}

fn deployed(
    colmena: &Colmena,
    asked: &[&str],
    options: &DeployOptions,
) -> (Arc<Hub>, Outcome, NodeStates, HealthReport) {
    let hub = Arc::new(Hub::default());
    let runs = drakeflake_fleet::apply_runs(&placed(asked, &[], options), options).unwrap();
    let nodes: Vec<NodeName> = runs.iter().flat_map(|each| each.nodes.clone()).collect();
    let deploy = Deploy {
        dir: &fixture(),
        nodes: &nodes,
        runs: &runs,
        records: None,
        hive_on_node: &BTreeSet::new(),
    };

    let told = Told::default();
    let outcome = Exclusive::detached(&hub).deploy_with(colmena, &deploy, &told.report());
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

    (hub, outcome, progress_of(messages).pop().unwrap(), health)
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
