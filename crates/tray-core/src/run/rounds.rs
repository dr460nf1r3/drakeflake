//! The checks that run beside the update check.

use std::time::SystemTime;

use drakeflake_config::Config;
use drakeflake_flake::Nix;

use super::fleet::FleetRounds;
use super::pulls::PullRounds;
use crate::state::State;

pub struct Rounds {
    fleet: FleetRounds,
    pulls: PullRounds,
}

#[derive(Debug, Clone, Copy)]
pub struct Next {
    fleet: Option<SystemTime>,
    pulls: Option<SystemTime>,
}

impl Rounds {
    pub fn new(nix: &Nix) -> Self {
        Self {
            fleet: FleetRounds::new(nix),
            pulls: PullRounds::new(nix),
        }
    }

    pub const fn is_running(&self) -> bool {
        self.fleet.is_running() || self.pulls.is_running()
    }

    pub fn next(&self, started: SystemTime, config: &Config, now: SystemTime) -> Next {
        Next {
            fleet: self.fleet.next(started, &config.fleet, now),
            pulls: self.pulls.next(started, &config.pull_requests, now),
        }
    }

    /// `true` when `current` changed.
    pub fn step(
        &mut self,
        config: Config,
        next: Next,
        current: &mut State,
        notify: &impl Fn(&str, &str),
    ) -> bool {
        let fleet = self
            .fleet
            .step(config.fleet.clone(), next.fleet, &mut current.fleet, notify);

        self.pulls
            .step(config, next.pulls, &mut current.pulls, notify)
            || fleet
    }

    pub fn cancel(&self) {
        self.fleet.cancel();
        self.pulls.cancel();
    }
}

impl Next {
    pub fn wake(self, other: SystemTime) -> SystemTime {
        self.fleet
            .into_iter()
            .chain(self.pulls)
            .fold(other, SystemTime::min)
    }
}
