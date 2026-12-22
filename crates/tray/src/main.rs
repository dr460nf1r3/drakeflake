#[cfg(target_os = "linux")]
mod notify;
#[cfg(target_os = "linux")]
mod tray;
#[cfg(target_os = "linux")]
mod watch;

#[cfg(target_os = "linux")]
fn main() {
    use std::io::Write as _;
    use std::sync::mpsc;

    use drakeflake_tray_core::State;
    use ksni::blocking::TrayMethods as _;

    let nix = match drakeflake_tray_core::start("drakeflake-tray") {
        drakeflake_tray_core::Start::Tray(nix) => nix,
        drakeflake_tray_core::Start::CheckOnce(code) => std::process::exit(code),
    };

    // Held (locked) until the process exits: one tray per user session.
    let _instance = drakeflake_tray_core::single_instance_or_exit();

    drakeflake_tray_core::watch::start(&nix, watch::open);

    let (requests, receiver) = mpsc::channel();
    let icon = tray::Tray {
        state: State::default(),
        requests,
    };

    let handle = match icon.spawn() {
        Ok(handle) => handle,
        Err(error) => {
            drakeflake_log::error!("no system tray: {error}");

            // The log already has it, so a closed stderr loses nothing.
            writeln!(
                std::io::stderr(),
                "drakeflake-tray: no system tray: {error}"
            )
            .ok();
            std::process::exit(1);
        }
    };

    let exec = nix.context().clone();

    drakeflake_tray_core::run(
        &nix,
        &receiver,
        |state| {
            let state = state.clone();
            handle.update(move |shown| shown.state = state);
        },
        |summary, body| notify::notify(&exec, summary, body),
    );
    handle.shutdown().wait();
}

#[cfg(not(target_os = "linux"))]
fn main() {
    use std::io::Write as _;

    // The exit code still tells the failure when stderr is closed.
    writeln!(
        std::io::stderr(),
        "drakeflake-tray is the Linux tray: use drakeflake-tray-macos on macOS"
    )
    .ok();
    std::process::exit(1);
}
