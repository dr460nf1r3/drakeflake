use std::sync::Arc;

use super::super::*;
use crate::hub::Hub;
use crate::hub::argv::arg;

#[test]
fn a_program_that_never_pauses_is_shown_and_can_be_cancelled() {
    let hub = Arc::new(Hub::default());
    let run = Exclusive::detached(&hub);
    let cancel = run.cancel_token();
    let worker = std::thread::spawn(move || {
        run.stream_pty(OsStr::new("yes"), &[arg("alpha")], Path::new("/"))
    });

    let mut shown = false;
    let started = Instant::now();

    while !shown && started.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(20));
        shown = !hub.mail.console.take().is_empty();
    }

    cancel.cancel();
    let cancelled_at = Instant::now();

    while !worker.is_finished() && cancelled_at.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(20));
    }

    assert!(shown, "no frame while the program writes");
    assert!(worker.is_finished(), "the cancel waits for the output");
}
