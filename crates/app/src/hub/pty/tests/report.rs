use std::sync::Arc;

use super::super::*;
use crate::hub::Hub;
use crate::hub::test_support::console_lines;

#[test]
fn exits_are_reported_as_success_failure_or_cancel() {
    use std::os::unix::process::ExitStatusExt as _;

    let success = ExitStatus::from_raw(0);
    let failure = ExitStatus::from_raw(1 << 8);

    for (status, cancelled, outcome, line) in [
        (
            Exit::Status(success),
            false,
            Outcome::Succeeded,
            Some("Finished successfully."),
        ),
        (
            Exit::Status(success),
            true,
            Outcome::Succeeded,
            Some("The program ended without an error after the cancel."),
        ),
        (
            Exit::Status(failure),
            false,
            Outcome::Failed,
            Some("Failed (exit status: 1)."),
        ),
        (
            Exit::Status(failure),
            true,
            Outcome::Cancelled,
            Some("Cancelled (exit status: 1)."),
        ),
        (Exit::NotStarted, false, Outcome::Failed, None),
        (
            Exit::NotStarted,
            true,
            Outcome::Cancelled,
            Some("Cancelled."),
        ),
        (
            Exit::Abandoned(42),
            true,
            Outcome::Failed,
            Some("Gave up waiting. The program is still running (pid 42)."),
        ),
    ] {
        let hub = Arc::new(Hub::default());
        let run = Exclusive::detached(&hub);
        if cancelled {
            run.request_cancel();
        }

        assert_eq!(run.report_exit(status), outcome, "{status:?} {cancelled}");
        assert_eq!(
            console_lines(&hub),
            line.map(str::to_owned).into_iter().collect::<Vec<_>>(),
            "{status:?} {cancelled}"
        );
    }
}
