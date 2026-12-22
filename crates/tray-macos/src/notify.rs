//! Notifications go through `osascript`, because the unsigned nix build cannot use `UNUserNotificationCenter`.
//! The texts go in as arguments, never into the script itself.
use core::time::Duration;

use drakeflake_tray_core::Context;

const NOTIFY_TIMEOUT: Duration = Duration::from_secs(10);

const SCRIPT: [&str; 6] = [
    "-e",
    "on run argv",
    "-e",
    "display notification (item 2 of argv) with title \"DrakeFlake\" subtitle (item 1 of argv) sound name \"Glass\"",
    "-e",
    "end run",
];

pub fn notify(exec: &Context, summary: &str, body: &str) {
    let args = SCRIPT.into_iter().chain([summary, body]);

    // The runner logs a failure itself.
    if exec
        .command("/usr/bin/osascript", args, NOTIFY_TIMEOUT)
        .is_ok_and(|captured| captured.success())
    {
        drakeflake_log::debug!("notified: {summary}");
    }
}
