use std::sync::Arc;

use super::super::*;
use crate::hub::argv::arg;
use crate::hub::test_support::console_lines;
use crate::hub::{Hub, Stop, SystemMsg};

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

fn helper_ends(script: &str) -> (Outcome, Vec<Stop>) {
    let hub = Arc::new(Hub::default());
    let command = ["sh", "-c", script].map(arg);
    let outcome = Exclusive::detached(&hub).stream_helper(&command, Path::new("/"), None);

    (outcome, stops_of(&hub))
}

fn stops_of(hub: &Hub) -> Vec<Stop> {
    hub.mail()
        .system
        .take()
        .into_iter()
        .filter_map(|message| {
            if let SystemMsg::Stopped(stop) = message {
                Some(stop)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn an_end_that_somebody_chose_is_no_failure() {
    for (script, outcome, stops) in [
        ("exit 0", Outcome::Succeeded, vec![]),
        ("exit 5", Outcome::Failed, vec![]),
        ("exit 1", Outcome::Cancelled, vec![Stop::NoRights]),
        ("exit 126", Outcome::Cancelled, vec![Stop::NoRights]),
        ("exit 6", Outcome::Cancelled, vec![Stop::WentBack]),
    ] {
        assert_eq!(helper_ends(script), (outcome, stops), "{script}");
    }
}

#[test]
fn a_password_refused_below_nh_is_no_failure() {
    for (said, outcome, stops) in [
        (
            "Error executing command as another user: Request dismissed",
            Outcome::Cancelled,
            vec![Stop::NoRights],
        ),
        ("Error: the build failed", Outcome::Failed, vec![]),
    ] {
        let hub = Arc::new(Hub::default());
        let script = format!("echo '{said}'; echo 'Error: Command failed'; exit 1");
        let args = ["-c", &script].map(arg);
        let run = Exclusive::detached(&hub);

        let ended = run.stream_pty(OsStr::new("sh"), &args, Path::new("/"));

        assert_eq!((ended, stops_of(&hub)), (outcome, stops), "{said}");
    }
}

#[test]
fn a_no_to_nh_hides_the_error_it_ends_with() {
    let hub = Arc::new(Hub::default());
    let script =
        "printf 'Apply the config? [y/N] '; read reply; echo 'Error: src/nixos.rs:1'; exit 1";

    let mut messages = std::thread::scope(|scope| {
        let run = scope.spawn(|| {
            Exclusive::detached(&hub).stream_pty(
                OsStr::new("sh"),
                &["-c", script].map(arg),
                Path::new("/"),
            )
        });

        let mut messages = Vec::new();

        while !run.is_finished() {
            for message in hub.mail().console.take() {
                if matches!(message, ConsoleMsg::Prompt(Some(_))) {
                    hub.answer(Answer::No);
                }

                messages.push(message);
            }

            std::thread::sleep(Duration::from_millis(10));
        }

        assert_eq!(run.join().unwrap(), Outcome::Cancelled);
        messages
    });

    messages.extend(hub.mail().console.take());
    let said = format!("{messages:?}");
    assert!(said.contains("Apply the config?"), "{said}");
    assert!(!said.contains("src/nixos.rs"), "{said}");
}
