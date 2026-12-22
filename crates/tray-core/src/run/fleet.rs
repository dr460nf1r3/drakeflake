//! The fleet part of the tray loop: one round of checks at a time, on the Fleet interval.

use std::time::SystemTime;

use drakeflake_flake::Nix;

use super::FIRST_CHECK;
use crate::fleet::{FleetState, Round, check_round, report_fleet};
use crate::worker::{Poll, Worker};

pub struct FleetRounds {
    nix: Nix,
    running: Option<Worker<Round>>,
    last: Option<SystemTime>,
}

impl FleetRounds {
    pub fn new(nix: &Nix) -> Self {
        Self {
            nix: nix.clone(),
            running: None,
            last: None,
        }
    }

    pub const fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// The fleet waits for the login to settle like the update check. `None` without a flake.
    pub fn next(
        &self,
        started: SystemTime,
        fleet: &drakeflake_config::Fleet,
        now: SystemTime,
    ) -> Option<SystemTime> {
        fleet.tray_flakes().next()?;

        Some(self.last.map_or_else(
            || started.min(now) + FIRST_CHECK,
            |at| at.min(now) + fleet.status_every(),
        ))
    }

    /// Starts a round when one is due and takes a finished one. `true` when `shown` changed.
    pub fn step(
        &mut self,
        fleet: drakeflake_config::Fleet,
        next: Option<SystemTime>,
        shown: &mut FleetState,
        notify: &impl Fn(&str, &str),
    ) -> bool {
        let Some(next) = next else {
            self.cancel();
            self.running = None;
            let changed = !shown.is_empty();
            *shown = FleetState::default();
            return changed;
        };

        if SystemTime::now() >= next && self.running.is_none() {
            self.last = Some(SystemTime::now());
            self.running = start(&self.nix, fleet);
        }

        match self.running.as_ref().map(Worker::poll) {
            None | Some(Poll::Running) => false,
            Some(Poll::Done(round)) => {
                self.running = None;
                let checked = shown.after(round);
                report_fleet(shown, &checked, notify);
                *shown = checked;
                true
            }
            // A lost round changes nothing, so the next one compares with the last known state.
            Some(Poll::Lost) => {
                self.running = None;
                drakeflake_log::warn!("the fleet check stopped without a result");
                false
            }
        }
    }

    pub fn cancel(&self) {
        if let Some(worker) = &self.running {
            worker.cancel();
        }
    }
}

/// A deploy, roll back or install in the app changes nodes on purpose, so this round is skipped.
fn start(nix: &Nix, fleet: drakeflake_config::Fleet) -> Option<Worker<Round>> {
    if drakeflake_config::fleet_busy() {
        drakeflake_log::info!("skipping the fleet check while DrakeFlake changes nodes");
        return None;
    }

    Some(Worker::named("fleet-check", nix, move |worker| {
        check_round(worker, &fleet)
    }))
}

#[cfg(test)]
mod tests;
