use core::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[test]
fn the_default_hook_runs_without_a_crash_log() {
    let reached = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&reached);
    std::panic::set_hook(Box::new(super::hook(
        move |_| seen.store(true, Ordering::SeqCst),
        || None,
    )));

    let result = std::panic::catch_unwind(|| panic!("a test panic"));
    drop(std::panic::take_hook());

    assert!(result.is_err());
    assert!(reached.load(Ordering::SeqCst));
}
