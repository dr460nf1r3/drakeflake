//! Qt aborts (qFatal) when the GPU backend fails, so the renderer is probed in a child process first.

use core::time::Duration;
use std::ffi::OsString;
use std::io::Write as _;

use drakeflake_exec::Context;
use qtbridge::QApp;

use crate::environment::BeforeThreads;

pub const PROBE_ARG: &str = "--drakeflake-probe-graphics";

const PROBE_TIMEOUT: Duration = Duration::from_secs(10);

const PROBE_QML: &[u8] = br#"import QtQuick
Window {
    width: 1
    height: 1
    visible: true
    color: "transparent"
    opacity: 0
    flags: Qt.FramelessWindowHint | Qt.WindowDoesNotAcceptFocus | Qt.Tool
    onFrameSwapped: Qt.quit()
    Timer { interval: 4000; running: true; onTriggered: Qt.exit(3) }
}
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Renderer {
    FromEnvironment,
    Hardware,
    Software,
}

impl Renderer {
    #[must_use = "only names the renderer"]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FromEnvironment => "set by the environment",
            Self::Hardware => "hardware",
            Self::Software => "software",
        }
    }
}

/// Reads the arguments as `OsString`, because `std::env::args` panics on one that is not UTF-8.
pub fn probe_requested(args: impl IntoIterator<Item = OsString>) -> bool {
    args.into_iter().nth(1).is_some_and(|arg| arg == PROBE_ARG)
}

pub fn run_probe() -> i32 {
    let mut app = QApp::new();
    app.load_qml(PROBE_QML);
    app.run()
}

pub fn choose_renderer(start: &BeforeThreads, exec: &Context) -> Renderer {
    if std::env::var_os("QT_QUICK_BACKEND").is_some()
        || std::env::var_os("QSG_RHI_BACKEND").is_some()
    {
        return Renderer::FromEnvironment;
    }

    let forced = std::env::var("DRAKEFLAKE_SOFTWARE_RENDERING").is_ok_and(|value| value == "1");

    if !forced && probe(exec) {
        return Renderer::Hardware;
    }

    if !forced {
        writeln!(
            std::io::stderr(),
            "drakeflake: hardware-accelerated rendering is unavailable. Using software rendering"
        )
        .ok();
    }

    crate::environment::set_env(start, "QT_QUICK_BACKEND", "software");

    Renderer::Software
}

fn probe(exec: &Context) -> bool {
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            log::warn!("cannot find the program for the graphics probe: {error}");
            return false;
        }
    };

    match exec.command(&exe, [PROBE_ARG], PROBE_TIMEOUT) {
        Ok(captured) => {
            log::debug!(
                "graphics probe success: {}, stderr: {}",
                captured.success(),
                captured.stderr().trim()
            );
            captured.success()
        }
        Err(error) => {
            log::warn!("graphics probe failed to run: {error}");
            false
        }
    }
}

#[cfg(test)]
mod tests;
