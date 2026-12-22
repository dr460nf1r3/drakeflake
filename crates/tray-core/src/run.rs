use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use drakeflake_flake::Nix;

use crate::check::{Notified, check};
use crate::error::CheckError;
use crate::health::{Health, report_health};
use crate::state::{CheckStatus, Request, State};
use crate::worker::{CheckResult, Poll, Worker};

/// The first update check waits until the session has settled after login.
const FIRST_CHECK: Duration = Duration::from_secs(120);
/// The longest sleep: changed settings apply within it.
const SETTINGS_EVERY: Duration = Duration::from_mins(1);
/// How often a running update check is asked for its result.
const RESULT_POLL: Duration = Duration::from_millis(500);

/// Wall-clock time, because a monotonic clock stops during suspend and a check would be skipped after a night of sleep.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Schedule {
    started: SystemTime,
    last_check: Option<SystemTime>,
    last_health: Option<SystemTime>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Due {
    next_check: Option<SystemTime>,
    next_health: SystemTime,
    wake: SystemTime,
}

impl Schedule {
    /// A clock set back pulls past times to `now`, so no check waits for the jump to pass.
    /// The wake-up is never later than [`SETTINGS_EVERY`] after `now`, so changed settings apply.
    fn due(&self, settings: drakeflake_config::Tray, now: SystemTime) -> Due {
        let started = self.started.min(now);
        let last_check = self.last_check.map(|at| at.min(now));
        let last_health = self.last_health.map(|at| at.min(now));

        let next_check = settings
            .updates
            .then(|| last_check.map_or(started + FIRST_CHECK, |at| at + settings.check_every()));

        let next_health = last_health.map_or(started, |at| at + settings.health_every());
        let wake = next_check
            .unwrap_or(next_health)
            .min(next_health)
            .min(now + SETTINGS_EVERY);

        Due {
            next_check,
            next_health,
            wake,
        }
    }
}

pub fn run(
    nix: &Nix,
    requests: &mpsc::Receiver<Request>,
    mut show: impl FnMut(&State),
    notify: impl Fn(&str, &str),
) {
    let mut schedule = Schedule {
        started: SystemTime::now(),
        last_check: None,
        last_health: None,
    };

    let mut notified = Notified::default();
    let mut running: Option<Worker> = None;

    // The last result stays on show while the next check runs.
    let mut current = State::default();

    loop {
        let settings = drakeflake_config::load().config.tray;
        let Due {
            next_check,
            next_health,
            mut wake,
        } = schedule.due(settings, SystemTime::now());

        if running.is_some() {
            wake = wake.min(SystemTime::now() + RESULT_POLL);
        }

        let checking_now = match requests.recv_timeout(until(wake)) {
            Ok(Request::Quit) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Ok(Request::Check) => true,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                next_check.is_some_and(|at| SystemTime::now() >= at)
            }
        };

        if !settings.updates && !current.updates.is_empty() {
            current.updates.clear();
            notified.clear();
            show(&current);
        }

        if SystemTime::now() >= next_health {
            schedule.last_health = Some(SystemTime::now());
            let health = Health::read(settings, nix.context());
            if health != current.health {
                report_health(&current.health, &health, &notify);
                current.health = health;
                show(&current);
            }
        }

        if checking_now && running.is_none() {
            current.check = CheckStatus::Running;
            show(&current);
            running = Some(Worker::start(nix, check));
        }

        let Some(result) = running.as_ref().and_then(finished) else {
            continue;
        };

        running = None;
        schedule.last_check = Some(SystemTime::now());
        notified.report(&result, &notify);
        let checked = State::from_result(result, &current.updates);
        current = State {
            health: current.health,
            ..checked
        };
        show(&current);
    }

    if let Some(worker) = running {
        worker.cancel();
    }
}

fn until(wake: SystemTime) -> Duration {
    wake.duration_since(SystemTime::now())
        .unwrap_or(Duration::ZERO)
}

fn finished(worker: &Worker) -> Option<CheckResult> {
    match worker.poll() {
        Poll::Running => None,
        Poll::Done(result) => Some(result),
        Poll::Lost => Some(Err(CheckError::Lost)),
    }
}

#[cfg(test)]
mod tests;
