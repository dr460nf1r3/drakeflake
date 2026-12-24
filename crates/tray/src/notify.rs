use core::time::Duration;

use drakeflake_tray_core::Context;

const NOTIFY_TIMEOUT: Duration = Duration::from_secs(10);

/// `busctl` comes with systemd, so no D-Bus library is linked for this.
pub fn notify(exec: &Context, summary: &str, body: &str) {
    let body = escaped(body);
    let args = [
        "--user",
        "call",
        "org.freedesktop.Notifications",
        "/org/freedesktop/Notifications",
        "org.freedesktop.Notifications",
        "Notify",
        "susssasa{sv}i",
        "DrakeFlake",
        "0",
        "drakeflake",
        summary,
        &body,
        "0",
        "1",
        "desktop-entry",
        "s",
        "drakeflake",
        "-1",
    ];

    // The runner logs a failure itself.
    if exec
        .command("busctl", args, NOTIFY_TIMEOUT)
        .is_ok_and(|captured| captured.success())
    {
        drakeflake_log::debug!("notified: {summary}");
    }
}

/// Servers read the body as markup, and the summary as plain text.
fn escaped(body: &str) -> String {
    body.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests;
