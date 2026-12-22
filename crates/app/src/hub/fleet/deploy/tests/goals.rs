//! Goals and options that act on one node: keys only and the reboot.

use super::*;

fn keys_only(nodes: &[&str], records: &RecordFile) -> (Arc<Hub>, Outcome, Vec<FleetMsg>) {
    run(&Run {
        nodes,
        own: &[],
        goal: Goal::UploadKeys,
        records: Some(records),
        part: Part::Whole,
    })
}

fn health_checked(messages: &[FleetMsg]) -> bool {
    messages
        .iter()
        .any(|message| matches!(message, FleetMsg::Health(report) if !report.nodes.is_empty()))
}

#[test]
fn keys_only_uploads_keys_and_records_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = RecordFile::at(dir.path().join("fleet/rollback.json"));
    let (hub, outcome, messages) = keys_only(&["alpha"], &file);
    let checked = health_checked(&messages);

    let words: Vec<&str> = progress_of(messages)
        .iter()
        .map(|states| states["alpha"].word())
        .collect();

    assert_eq!(outcome, Outcome::Succeeded);
    assert_eq!(words, ["keys", "done", "done"]);
    assert!(!dir.path().join("fleet/rollback.json").exists());
    assert!(!checked, "keys only got a health check");
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.ends_with("apply --verbose --on alpha upload-keys")),
        "{:?}",
        console_lines(&hub)
    );
}

#[test]
fn keys_only_fails_for_an_offline_node() {
    let dir = tempfile::tempdir().unwrap();
    let file = RecordFile::at(dir.path().join("fleet/rollback.json"));
    let (_hub, outcome, messages) = keys_only(&["alpha", "beta"], &file);
    let states = progress_of(messages).pop().unwrap();

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(states["alpha"], NodeProgress::Done);
    assert_eq!(
        states["beta"],
        NodeProgress::Failed(Some("Child process exited with error code: 255".to_owned()))
    );
}

fn boot_with_reboot() -> NodeOptions {
    NodeOptions {
        goal: Goal::Boot,
        reboot: true,
        ..NodeOptions::from(&DeployOptions::default())
    }
}

/// The stub's boot builds a system that alpha does not run, so the health check after the reboot
/// finds the other system. That it ran at all is what a boot without a reboot never gets.
#[test]
fn a_boot_with_a_reboot_shows_the_reboot_and_gets_a_health_check() {
    let dir = tempfile::tempdir().unwrap();
    let file = RecordFile::at(dir.path().join("fleet/rollback.json"));
    let (hub, outcome, messages) = run(&Run {
        nodes: &["alpha"],
        own: &[boot_with_reboot()],
        goal: Goal::Boot,
        records: Some(&file),
        part: Part::Whole,
    });

    let checked = health_checked(&messages);

    let words: Vec<&str> = progress_of(messages)
        .iter()
        .map(|states| states["alpha"].word())
        .collect();

    assert_eq!(outcome, Outcome::Succeeded);
    assert!(words.contains(&"rebooting"), "{words:?}");
    assert_eq!(words.last(), Some(&"done"));
    assert!(checked, "a boot with a reboot got no health check");
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.ends_with("apply --verbose --reboot --on alpha boot")),
        "{:?}",
        console_lines(&hub)
    );
}

#[test]
fn a_boot_without_a_reboot_gets_no_health_check() {
    let dir = tempfile::tempdir().unwrap();
    let file = RecordFile::at(dir.path().join("fleet/rollback.json"));
    let (_hub, outcome, messages) = run(&Run {
        nodes: &["alpha"],
        own: &[],
        goal: Goal::Boot,
        records: Some(&file),
        part: Part::Whole,
    });

    assert_eq!(outcome, Outcome::Succeeded);
    assert!(!health_checked(&messages));
}

#[test]
fn the_health_check_waits_twice_as_long_after_a_reboot() {
    let setting = core::time::Duration::from_secs(120);

    assert_eq!(after::Wait::Plain.timeout(setting), setting);
    assert_eq!(
        after::Wait::AfterReboot.timeout(setting),
        core::time::Duration::from_secs(240)
    );
}
