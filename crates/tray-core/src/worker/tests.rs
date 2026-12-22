use core::time::Duration;
use std::time::Instant;

use super::*;
use crate::error::CheckError;

fn wait_for(worker: &Worker) -> Poll {
    let deadline = Instant::now() + Duration::from_secs(5);

    loop {
        match worker.poll() {
            Poll::Running if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            other @ (Poll::Running | Poll::Done(_) | Poll::Lost) => return other,
        }
    }
}

#[test]
fn a_finished_check_hands_over_its_result() {
    let worker = Worker::start(&Nix::system(), |_| Ok(Vec::new()));

    assert!(matches!(wait_for(&worker), Poll::Done(Ok(updates)) if updates.is_empty()));
}

#[test]
fn a_cancelled_check_stops_without_cancelling_the_tray() {
    let tray = Nix::system();
    let worker = Worker::start(&tray, |nix| {
        while !nix.is_cancelled() {
            std::thread::sleep(Duration::from_millis(5));
        }

        Err(CheckError::NotLocal)
    });

    assert!(matches!(worker.poll(), Poll::Running));

    worker.cancel();

    assert!(matches!(
        wait_for(&worker),
        Poll::Done(Err(CheckError::NotLocal))
    ));
    assert!(!tray.is_cancelled());
}

#[test]
fn a_check_that_dies_is_reported_as_lost() {
    let worker = Worker::start(&Nix::system(), |_| -> CheckResult {
        std::panic::resume_unwind(Box::new("boom"))
    });

    assert!(matches!(wait_for(&worker), Poll::Lost));
}
