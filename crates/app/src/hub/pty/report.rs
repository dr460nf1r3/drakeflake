use super::Exit;
use crate::hub::operations::{Exclusive, Outcome};

impl Exclusive {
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
