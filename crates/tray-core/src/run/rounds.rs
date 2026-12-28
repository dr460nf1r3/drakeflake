//! The checks that run beside the update check.

use std::time::SystemTime;

use drakeflake_config::{Config, PullCheck};
use drakeflake_flake::Nix;

use super::daily::{DAY, Daily};
use super::fleet::FleetRounds;
use crate::pulls::{PullsState, check_pulls};
use crate::remote::{Remote, check_remote};
use crate::state::State;
use crate::upgrade::{Upgrade, check_upgrade};
use crate::vulnerabilities::{Vulnerabilities, check_vulnerabilities};

pub struct Rounds {
    fleet: FleetRounds,
    pulls: Daily<PullsState>,
    vulnerabilities: Daily<Vulnerabilities>,
    upgrade: Daily<Upgrade>,
    remote: Daily<Remote>,
}

#[derive(Debug, Clone, Copy)]
pub struct Next {
    fleet: Option<SystemTime>,
    pulls: Option<SystemTime>,
    vulnerabilities: Option<SystemTime>,
    upgrade: Option<SystemTime>,
    remote: Option<SystemTime>,
}

impl Rounds {
    pub fn new(nix: &Nix) -> Self {
        Self {
            fleet: FleetRounds::new(nix),
            pulls: Daily::new(
                nix,
                "pulls-check",
                |config| config.pull_requests.every(),
                check_pulls,
            ),
            vulnerabilities: Daily::new(
                nix,
                "vulnerability-check",
                |_| DAY,
                |nix, config, ask| Some(check_vulnerabilities(nix, config, ask)),
            ),
            upgrade: Daily::new(
                nix,
                "upgrade-check",
                |_| DAY,
                |nix, config, ask| Some(check_upgrade(nix, config, ask)),
            ),
            remote: Daily::new(
                nix,
                "remote-check",
                |config| config.tray.check_every(),
                |nix, config, ask| Some(check_remote(nix, config, ask)),
            ),
        }
    }

    pub const fn is_running(&self) -> bool {
        self.fleet.is_running()
            || self.pulls.is_running()
            || self.vulnerabilities.is_running()
            || self.upgrade.is_running()
            || self.remote.is_running()
    }

    pub fn next(&self, started: SystemTime, config: &Config, now: SystemTime) -> Next {
        Next {
            fleet: self.fleet.next(started, &config.fleet, now),
            pulls: self.pulls.next(
                config.pull_requests.check == PullCheck::AppTray,
                started,
                now,
            ),
            vulnerabilities: self
                .vulnerabilities
                .next(config.tray.vulnerabilities, started, now),
            upgrade: self.upgrade.next(config.tray.upgrade, started, now),
            remote: self.remote.next(config.tray.remote, started, now),
        }
    }

    /// `true` when `current` changed.
    pub fn step(
        &mut self,
        config: &Config,
        next: Next,
        current: &mut State,
        notify: &impl Fn(&str, &str),
    ) -> bool {
        let fleet = self
            .fleet
            .step(config.fleet.clone(), next.fleet, &mut current.fleet, notify);

        let vulnerabilities = self.vulnerabilities.step(
            config,
            next.vulnerabilities,
            &mut current.vulnerabilities,
            notify,
        );

        let upgrade = self
            .upgrade
            .step(config, next.upgrade, &mut current.upgrade, notify);

        let remote = self
            .remote
            .step(config, next.remote, &mut current.remote, notify);

        let pulls = self
            .pulls
            .step(config, next.pulls, &mut current.pulls, notify);

        fleet || vulnerabilities || upgrade || remote || pulls
    }

    pub fn cancel(&self) {
        self.fleet.cancel();
        self.pulls.cancel();
        self.vulnerabilities.cancel();
        self.upgrade.cancel();
        self.remote.cancel();
    }
}

impl Next {
    pub fn wake(self, other: SystemTime) -> SystemTime {
        self.fleet
            .into_iter()
            .chain(self.pulls)
            .chain(self.vulnerabilities)
            .chain(self.upgrade)
            .chain(self.remote)
            .fold(other, SystemTime::min)
    }
}
