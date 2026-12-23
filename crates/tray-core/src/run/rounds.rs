//! The checks that run beside the update check.

use std::time::SystemTime;

use drakeflake_config::Config;
use drakeflake_flake::Nix;

use super::daily::Daily;
use super::fleet::FleetRounds;
use super::pulls::PullRounds;
use crate::state::State;
use crate::upgrade::{Upgrade, check_upgrade};
use crate::vulnerabilities::{Vulnerabilities, check_vulnerabilities};

pub struct Rounds {
    fleet: FleetRounds,
    pulls: PullRounds,
    vulnerabilities: Daily<Vulnerabilities>,
    upgrade: Daily<Upgrade>,
}

#[derive(Debug, Clone, Copy)]
pub struct Next {
    fleet: Option<SystemTime>,
    pulls: Option<SystemTime>,
    vulnerabilities: Option<SystemTime>,
    upgrade: Option<SystemTime>,
}

impl Rounds {
    pub fn new(nix: &Nix) -> Self {
        Self {
            fleet: FleetRounds::new(nix),
            pulls: PullRounds::new(nix),
            vulnerabilities: Daily::new(nix, "vulnerability-check", check_vulnerabilities),
            upgrade: Daily::new(nix, "upgrade-check", check_upgrade),
        }
    }

    pub const fn is_running(&self) -> bool {
        self.fleet.is_running()
            || self.pulls.is_running()
            || self.vulnerabilities.is_running()
            || self.upgrade.is_running()
    }

    pub fn next(&self, started: SystemTime, config: &Config, now: SystemTime) -> Next {
        Next {
            fleet: self.fleet.next(started, &config.fleet, now),
            pulls: self.pulls.next(started, &config.pull_requests, now),
            vulnerabilities: self
                .vulnerabilities
                .next(config.tray.vulnerabilities, started, now),
            upgrade: self.upgrade.next(config.tray.upgrade, started, now),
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

        let vulnerabilities = self.vulnerabilities.step(
            &config,
            next.vulnerabilities,
            &mut current.vulnerabilities,
            notify,
        );

        let upgrade = self
            .upgrade
            .step(&config, next.upgrade, &mut current.upgrade, notify);

        let pulls = self
            .pulls
            .step(config, next.pulls, &mut current.pulls, notify);

        fleet || vulnerabilities || upgrade || pulls
    }

    pub fn cancel(&self) {
        self.fleet.cancel();
        self.pulls.cancel();
        self.vulnerabilities.cancel();
        self.upgrade.cancel();
    }
}

impl Next {
    pub fn wake(self, other: SystemTime) -> SystemTime {
        self.fleet
            .into_iter()
            .chain(self.pulls)
            .chain(self.vulnerabilities)
            .chain(self.upgrade)
            .fold(other, SystemTime::min)
    }
}
