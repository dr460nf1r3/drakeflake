pub mod daily;
mod fleet;
mod pulls;
mod rounds;

use core::time::Duration;
use std::sync::mpsc;
use std::time::{Instant, SystemTime};

use drakeflake_flake::Nix;
use rounds::Rounds;

use crate::check::{CheckResult, InputUpdate, Notified, check};
use crate::error::CheckError;
use crate::health::{Health, report_health};
use crate::state::{CheckStatus, Request, State};
use crate::worker::{Poll, Worker};

/// The first update check waits until the session has settled after login.
const FIRST_CHECK: Duration = Duration::from_secs(120);
/// The longest sleep: changed settings apply within it.
const SETTINGS_EVERY: Duration = Duration::from_mins(1);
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

/// A running check wakes the loop every [`RESULT_POLL`], too often to read the config file each time.
#[derive(Debug, Default)]
struct Settings {
    config: drakeflake_config::Config,
    loaded: Option<Instant>,
}

impl Schedule {
    const fn new(started: SystemTime) -> Self {
        Self {
            started,
            last_check: None,
            last_health: None,
        }
    }

    /// A clock set back pulls past times to `now`, so no check waits for the jump to pass.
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

impl Settings {
    fn get(&mut self, busy: bool) -> drakeflake_config::Config {
        if !busy || self.stale(Instant::now()) {
            self.config = drakeflake_config::load().config;
            self.loaded = Some(Instant::now());
        }

        self.config.clone()
    }

    fn stale(&self, now: Instant) -> bool {
        self.loaded
            .is_none_or(|at| now.duration_since(at) >= SETTINGS_EVERY)
    }
}

pub fn run(
    nix: &Nix,
    requests: &mpsc::Receiver<Request>,
    mut show: impl FnMut(&State),
    notify: impl Fn(&str, &str),
) {
    let mut schedule = Schedule::new(SystemTime::now());

    let mut notified = Notified::default();
    let mut running: Option<Worker> = None;
    let mut rounds = Rounds::new(nix);
    let mut saved = Settings::default();
    let mut automatic = false;

    // The last result stays on show while the next check runs.
    let mut current = State::default();

    loop {
        let busy = running.is_some() || rounds.is_running();
        let config = saved.get(busy);
        let settings = config.tray;

        if current.list_targets(&config.targets) {
            show(&current);
        }

        let Due {
            next_check,
            next_health,
            wake,
        } = schedule.due(settings, SystemTime::now());

        let next_rounds = rounds.next(schedule.started, &config, SystemTime::now());

        let checking_now = match requests.recv_timeout(until(next_rounds.wake(wake), busy)) {
            Ok(Request::Quit) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Ok(Request::Check) => true,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                next_check.is_some_and(|at| SystemTime::now() >= at)
            }
        };

        if switched_off(&mut automatic, settings.updates) {
            forget_updates(&mut running, &mut current);
            notified.clear();
            show(&current);
        }

        if SystemTime::now() >= next_health {
            schedule.last_health = Some(SystemTime::now());

            let health = read_health(nix, settings, &mut current.health, &notify);

            if current.specialisations.refresh() || health {
                show(&current);
            }
        }

        if rounds.step(config, next_rounds, &mut current, &notify) {
            show(&current);
        }

        if checking_now && running.is_none() {
            current.check = CheckStatus::Running;
            show(&current);
            running = Some(start_check(nix, current.updates.clone()));
        }

        let Some(result) = running.as_ref().and_then(finished) else {
            continue;
        };

        running = None;
        schedule.last_check = Some(SystemTime::now());
        notified.report(&result, &notify);
        current = with_result(current, result);
        show(&current);
    }

    if let Some(worker) = running {
        worker.cancel();
    }

    rounds.cancel();
}

fn start_check(nix: &Nix, known: Vec<InputUpdate>) -> Worker {
    Worker::start(nix, move |nix| check(nix, &known))
}

/// `true` once for each time the automatic checks go off, so the result of a later manual one stays.
const fn switched_off(automatic: &mut bool, on: bool) -> bool {
    core::mem::replace(automatic, on) && !on
}

fn forget_updates(running: &mut Option<Worker>, current: &mut State) {
    if let Some(worker) = running.take() {
        worker.cancel();
    }

    current.updates.clear();
    current.check = CheckStatus::Never;
}

fn with_result(current: State, result: CheckResult) -> State {
    let checked = State::from_result(result, &current.updates);

    State {
        updates: checked.updates,
        check: checked.check,
        ..current
    }
}

/// `true` when the findings changed.
fn read_health(
    nix: &Nix,
    settings: drakeflake_config::Tray,
    shown: &mut Health,
    notify: &impl Fn(&str, &str),
) -> bool {
    let health = Health::read(settings, nix.context());

    if health == *shown {
        return false;
    }

    report_health(shown, &health, notify);
    *shown = health;
    true
}

/// A running check is polled for its result every [`RESULT_POLL`].
fn until(wake: SystemTime, busy: bool) -> Duration {
    if busy {
        return RESULT_POLL;
    }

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
