use std::sync::mpsc;

use drakeflake_flake::Nix;

use crate::check::CheckResult;

pub enum Poll<T = CheckResult> {
    Running,
    Done(T),
    Lost,
}

/// Runs one check off the loop, so Quit and health reads never wait for `git ls-remote` or ssh.
pub struct Worker<T = CheckResult> {
    nix: Nix,
    results: mpsc::Receiver<T>,
}

impl<T: Send + 'static> Worker<T> {
    pub fn start(nix: &Nix, job: impl FnOnce(&Nix) -> T + Send + 'static) -> Self {
        Self::named("update-check", nix, job)
    }

    pub fn named(name: &str, nix: &Nix, job: impl FnOnce(&Nix) -> T + Send + 'static) -> Self {
        let nix = nix.child();
        let (sender, results) = mpsc::channel();
        let worker_nix = nix.clone();
        let label = name.to_owned();

        let spawned = std::thread::Builder::new()
            .name(name.to_owned())
            .spawn(move || {
                if sender.send(job(&worker_nix)).is_err() {
                    drakeflake_log::debug!("{label} finished after the tray stopped");
                }
            });

        if let Err(error) = spawned {
            drakeflake_log::warn!("cannot start {name}: {error}");
        }

        Self { nix, results }
    }

    pub fn poll(&self) -> Poll<T> {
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
