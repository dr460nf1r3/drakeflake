//! Asks before this machine becomes another host of the flake.

use core::time::Duration;
use std::sync::mpsc::RecvTimeoutError;

use drakeflake_flake::{SystemKind, Target, local_hostname};
use drakeflake_render::OptionName;

use super::operations::{Exclusive, Outcome};
use super::pty::Answer;
use super::{ConsoleMsg, Mode, Question, Stop};

const POLL: Duration = Duration::from_millis(100);

impl Exclusive {
    /// An error is how the run ends. Called before anything is saved, so a no changes nothing.
    pub(super) fn confirm_host(&self, target: &Target, mode: Mode) -> Result<(), Outcome> {
        // A home of another user can only be saved.
        if !mode.needs_root() || target.kind == SystemKind::Home {
            return Ok(());
        }

        match local_hostname(self.nix().context()) {
            Some(local) if local != target.host.as_str() && !self.is_named(target, &local) => {
                self.ask(question(&local, target.host.as_str(), mode))
            }
            Some(_) | None => Ok(()),
        }
    }

    /// The name in the flake is often not the one that the host gives its machine.
    fn is_named(&self, target: &Target, local: &str) -> bool {
        let _activity = self
            .console()
            .activity("host-name", "Checking the name of the host…");

        drakeflake_flake::eval_value(self.nix(), target, &OptionName::from("networking.hostName"))
            .inspect_err(|error| log::warn!("no host name of {}: {error}", target.host))
            .is_ok_and(|name| name.as_str() == Some(local))
    }

    pub(super) fn ask(&self, question: String) -> Result<(), Outcome> {
        log::info!("asking: {question}");
        let answers = self.pty().wait_for_answer();

        self.mail().console.post(ConsoleMsg::Prompt(Some(Question {
            core: question.clone(),
            text: question,
            password: false,
        })));

        let answer = loop {
            match answers.recv_timeout(POLL) {
                Ok(answer) => break Some(answer),
                Err(RecvTimeoutError::Timeout) if !self.is_cancelled() => {}
                Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break None,
            }
        };

        self.mail().console.post(ConsoleMsg::Prompt(None));

        match answer {
            Some(Answer::Yes) => Ok(()),
            Some(Answer::No) => Err(self.stopped(Stop::Declined)),
            None => {
                self.console().warn("Cancelled.");
                Err(Outcome::Cancelled)
            }
        }
    }
}

fn question(local: &str, host: &str, mode: Mode) -> String {
    match mode {
        Mode::Boot => format!("This machine is {local}. Start it as {host} from the next boot on?"),
        Mode::Test => format!("This machine is {local}. Run it as {host} until the next boot?"),
        Mode::Save | Mode::Build | Mode::Vm | Mode::Guard | Mode::Switch => {
            format!("This machine is {local}. Switch it to {host}?")
        }
    }
}

#[cfg(test)]
mod tests;
