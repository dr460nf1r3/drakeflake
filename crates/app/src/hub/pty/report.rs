use std::ffi::OsString;
use std::path::Path;
use std::process::ExitStatus;

use drakeflake_exec::LineSink;
use drakeflake_plan::exit;

use super::{Exit, Watch};
use crate::hub::emulator::Emulator;
use crate::hub::guided::GuidedMsg;
use crate::hub::operations::{Exclusive, Outcome};
use crate::hub::{InputsMsg, Stop, SystemMsg};

/// run0 and sudo end with this code when they refuse. The helper never does.
const REFUSED_BY_TOOL: u8 = 1;

impl Exit {
    pub(super) fn is_success(self) -> bool {
        matches!(self, Self::Status(status) if status.success())
    }
}

impl Exclusive {
    /// Runs the root helper, whose exit code says whether somebody ended the run on purpose.
    pub(in crate::hub) fn stream_helper(
        &self,
        command: &[OsString],
        workdir: &Path,
        lines: Option<LineSink>,
    ) -> Outcome {
        let Some((program, args)) = command.split_first() else {
            return Outcome::Failed;
        };

        let quiet = lines.is_none();
        let watch = lines.map_or_else(Watch::quiet, Watch::tapped);
        let (exit, screen) = self.run_pty(program, args, workdir, watch);

        if !self.is_cancelled() {
            let stop = helper_stop(exit);

            // The code of a refusal is also the one of any other fault of run0, sudo and pkexec.
            if quiet && !exit.is_success() && stop != Some(Stop::WentBack) {
                self.show_final(&screen);
            }

            if let Some(stop) = stop {
                return self.stopped(stop);
            }
        }

        self.report_exit(exit)
    }

    pub(in crate::hub) fn stopped(&self, stop: Stop) -> Outcome {
        self.console().log(match stop {
            Stop::Declined => "You answered no, so it stopped there.",
            Stop::NoRights => "No administrator rights were given, so nothing was activated.",
            Stop::WentBack => "The new system was not kept. The previous one runs again.",
        });

        self.mail().system.post(SystemMsg::Stopped(stop));
        self.mail()
            .inputs
            .post(InputsMsg::Guided(GuidedMsg::Why(stop)));
        Outcome::Cancelled
    }

    pub(super) fn report_end(&self, exit: Exit, screen: &Emulator) -> Outcome {
        if !self.is_cancelled() && !exit.is_success() && refused_by_pkexec(screen) {
            return self.stopped(Stop::NoRights);
        }

        self.report_exit(exit)
    }

    pub(super) fn report_exit(&self, exit: Exit) -> Outcome {
        match exit {
            Exit::Status(status) if status.success() => {
                self.console().log(if self.is_cancelled() {
                    "The program ended without an error after the cancel."
                } else {
                    "Finished successfully."
                });
                Outcome::Succeeded
            }
            Exit::Status(status) if self.is_cancelled() => {
                self.console().warn(format!("Cancelled ({status})."));
                Outcome::Cancelled
            }
            Exit::Status(_) if self.pty().is_declined() => self.stopped(Stop::Declined),
            Exit::Status(status) => {
                self.console().error(format!("Failed ({status})."));
                Outcome::Failed
            }
            Exit::NotStarted if self.is_cancelled() => {
                self.console().warn("Cancelled.");
                Outcome::Cancelled
            }
            Exit::NotStarted => Outcome::Failed,
            Exit::Abandoned(pid) => {
                self.console().error(format!(
                    "Gave up waiting. The program is still running (pid {pid})."
                ));
                Outcome::Failed
            }
        }
    }
}

/// nh ends with its own code when pkexec refuses.
fn refused_by_pkexec(screen: &Emulator) -> bool {
    screen.rows().any(|row| {
        row.text()
            .contains("Error executing command as another user")
    })
}

fn helper_stop(ended: Exit) -> Option<Stop> {
    let Exit::Status(status) = ended else {
        return None;
    };

    match u8::try_from(status.code()?).ok()? {
        exit::WENT_BACK => Some(Stop::WentBack),
        exit::PKEXEC_DISMISSED | exit::PKEXEC_NOT_AUTHORIZED | REFUSED_BY_TOOL => {
            Some(Stop::NoRights)
        }
        _ => None,
    }
}

pub(super) fn log_screen(program: &str, screen: &Emulator, status: ExitStatus) {
    let level = if status.success() {
        log::Level::Debug
    } else {
        log::Level::Warn
    };

    if log::log_enabled!(target: "console", level) {
        let text = screen
            .rows()
            .map(|row| row.text())
            .collect::<Vec<_>>()
            .join("\n");

        log::log!(target: "console", level, "{program} output:\n{text}");
    }
}
