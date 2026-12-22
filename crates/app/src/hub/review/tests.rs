use core::time::Duration;
use std::time::Instant;

use super::super::test_support::console_lines;
use super::*;

#[test]
fn only_activating_modes_can_be_reviewed() {
    let hub = Arc::new(Hub::default());

    for mode in [Mode::Save, Mode::Build] {
        assert!(
            matches!(
                hub.review_apply(ManagedState::default(), mode),
                Err(HubError::Invalid(reason)) if reason == "Only switch, boot and test can be reviewed"
            ),
            "{mode:?}"
        );
    }

    assert!(!hub.operations().is_running(), "nothing was started");
}

#[test]
fn reviewing_without_a_system_fails_and_ends_the_operation() {
    let hub = Arc::new(Hub::default());

    hub.review_apply(ManagedState::default(), Mode::Switch)
        .unwrap();
    let started = Instant::now();
    while hub.operations().is_running() && started.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(10));
    }

    assert!(!hub.operations().is_running());
    assert_eq!(console_lines(&hub), vec!["No system is selected yet"]);
}
