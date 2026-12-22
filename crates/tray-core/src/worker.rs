use std::sync::mpsc;

use drakeflake_flake::Nix;

use crate::check::InputUpdate;
use crate::error::CheckError;

pub type CheckResult = Result<Vec<InputUpdate>, CheckError>;

pub enum Poll {
    Running,
    Done(CheckResult),
    Lost,
}

/// Runs one update check off the loop, so Quit and health reads never wait for `git ls-remote`.
pub struct Worker {
    nix: Nix,
    results: mpsc::Receiver<CheckResult>,
}

impl Worker {
    pub fn start(nix: &Nix, job: impl FnOnce(&Nix) -> CheckResult + Send + 'static) -> Self {
        let nix = nix.child();
        let (sender, results) = mpsc::channel();
        let worker_nix = nix.clone();

        let spawned = std::thread::Builder::new()
            .name("update-check".to_owned())
            .spawn(move || {
                if sender.send(job(&worker_nix)).is_err() {
                    drakeflake_log::debug!("the update check finished after the tray stopped");
                }
            });

        if let Err(error) = spawned {
            drakeflake_log::warn!("cannot start the update check: {error}");
        }

        Self { nix, results }
    }

    pub fn poll(&self) -> Poll {
        match self.results.try_recv() {
            Ok(result) => Poll::Done(result),
            Err(mpsc::TryRecvError::Empty) => Poll::Running,
            Err(mpsc::TryRecvError::Disconnected) => Poll::Lost,
        }
    }

    pub fn cancel(&self) {
        self.nix.cancel();
    }
}

#[cfg(test)]
mod tests;
