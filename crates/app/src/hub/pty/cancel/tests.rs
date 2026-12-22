use super::*;

#[test]
fn escalates_one_stage_at_a_time() {
    let mut cancellation = Cancellation::default();
    let start = Instant::now();

    assert_eq!(cancellation.due(start), Some(Stage::Interrupt));
    assert_eq!(cancellation.due(start), None);
    assert_eq!(cancellation.due(start + TERM_AFTER / 2), None);
    assert_eq!(cancellation.due(start + TERM_AFTER), Some(Stage::Terminate));
    assert_eq!(cancellation.due(start + TERM_AFTER), None);
    assert_eq!(
        cancellation.due(start + TERM_AFTER + KILL_AFTER),
        Some(Stage::Kill)
    );
    assert_eq!(cancellation.due(start + TERM_AFTER + KILL_AFTER * 2), None);
}

#[test]
fn only_a_kill_starts_the_grace_period() {
    let mut cancellation = Cancellation::default();
    let start = Instant::now();
    let killed = start + TERM_AFTER + KILL_AFTER;

    cancellation.due(start);
    cancellation.due(start + TERM_AFTER);
    assert!(!cancellation.overdue(killed + KILL_GRACE));

    cancellation.due(killed);
    assert!(!cancellation.overdue(killed));
    assert!(cancellation.overdue(killed + KILL_GRACE));
}
