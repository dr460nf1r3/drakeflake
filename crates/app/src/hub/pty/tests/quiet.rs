use std::sync::Arc;

use super::super::*;
use crate::hub::Hub;
use crate::hub::argv::arg;
use crate::hub::test_support::console_lines;

#[test]
fn quiet_runs_report_only_how_they_ended() {
    let hub = Arc::new(Hub::default());
    let outcome = Exclusive::detached(&hub).stream_pty_quiet(
        OsStr::new("sh"),
        &[arg("-c"), arg("echo noisy; exit 0")],
        Path::new("/"),
    );

    let mut screens = Vec::new();
    let mut lines = Vec::new();

    for message in hub.mail.console.take() {
        match message {
            ConsoleMsg::Screen { session, changes } => screens.push((session, changes)),
            ConsoleMsg::Lines(shown) => lines.extend(shown),
            ConsoleMsg::Error(shown) => lines.push(shown),
            ConsoleMsg::Prompt(_) | ConsoleMsg::HomeConflict(_) | ConsoleMsg::Explain(_) => {}
        }
    }

    assert_eq!(outcome, Outcome::Succeeded);
    assert!(screens.is_empty(), "a quiet run shows no output");
    assert_eq!(lines, ["Finished successfully."]);
}

#[test]
fn quiet_failures_show_what_the_program_wrote() {
    let hub = Arc::new(Hub::default());
    let outcome = Exclusive::detached(&hub).stream_pty_quiet(
        OsStr::new("sh"),
        &[arg("-c"), arg("echo boom; exit 1")],
        Path::new("/"),
    );

    assert_eq!(outcome, Outcome::Failed);
    assert_eq!(console_lines(&hub), ["boom", "Failed (exit status: 1)."]);
}
