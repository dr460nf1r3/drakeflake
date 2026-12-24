//! The pull request part of the tray loop.

use core::time::Duration;
use std::time::SystemTime;

use drakeflake_config::{Config, PullCheck, PullRequests};
use drakeflake_flake::Nix;
use drakeflake_pulls::PullsError;

use super::FIRST_CHECK;
use crate::pulls::{Ask, News, PullsState, Round, Task, check_round, report_pulls};
use crate::worker::{Poll, Worker};

/// Reads the list and the lock file this often, so an update in the app soon ends the reminder.
const READ_EVERY: Duration = Duration::from_mins(5);

pub struct PullRounds {
    nix: Nix,
    running: Option<Worker<Result<Round, PullsError>>>,
    last: Option<SystemTime>,
    /// When GitHub was asked last, also without success.
    asked: Option<SystemTime>,
}

impl PullRounds {
    pub fn new(nix: &Nix) -> Self {
        Self {
            nix: nix.clone(),
            running: None,
            last: None,
            asked: None,
        }
    }

    pub const fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// `None` while the tray has no part in the checks.
    pub fn next(
        &self,
        started: SystemTime,
        settings: &PullRequests,
        now: SystemTime,
    ) -> Option<SystemTime> {
        (settings.check == PullCheck::AppTray).then(|| {
            self.last.map_or_else(
                || started.min(now) + FIRST_CHECK,
                |at| at.min(now) + READ_EVERY,
            )
        })
    }

    /// Starts a round when one is due and takes a finished one. `true` when `shown` changed.
    pub fn step(
        &mut self,
        config: Config,
        next: Option<SystemTime>,
        shown: &mut PullsState,
        notify: &impl Fn(&str, &str),
    ) -> bool {
        let Some(next) = next else {
            self.cancel();
            self.running = None;
            return replace(shown, PullsState::default());
        };

        let now = SystemTime::now();

        if now >= next && self.running.is_none() {
            let task = Task {
                ask: self.may_ask(&config.pull_requests, now),
                news: News::Take,
            };

            self.last = Some(now);
            self.running = Some(Worker::named("pulls-check", &self.nix, move |nix| {
                check_round(nix.context(), &config, task)
            }));
        }

        let result = match self.running.as_ref().map(Worker::poll) {
            None | Some(Poll::Running) => return false,
            Some(Poll::Done(result)) => result,
            Some(Poll::Lost) => {
                self.running = None;
                drakeflake_log::warn!("the pull request check stopped without a result");
                return false;
            }
        };

        self.running = None;

        match result {
            Ok(round) => {
                if round.asked {
                    self.asked = Some(now);
                }

                if let Some(failure) = round.failure {
                    drakeflake_log::warn!("pull requests not checked: {failure}");
                }

                report_pulls(&round.news, notify);
                replace(shown, round.state)
            }
            Err(error) => {
                drakeflake_log::warn!("pull requests not read: {error}");
                false
            }
        }
    }

    /// A failed check leaves its entries due, so the interval also counts from the last try.
    fn may_ask(&self, settings: &PullRequests, now: SystemTime) -> Ask {
        match self.asked {
            Some(at) if now < at.min(now) + settings.every() => Ask::Never,
            Some(_) | None => Ask::WhenDue,
        }
    }

    pub fn cancel(&self) {
        if let Some(worker) = &self.running {
            worker.cancel();
        }
    }
}

fn replace(shown: &mut PullsState, state: PullsState) -> bool {
    let changed = *shown != state;
    *shown = state;
    changed
}

#[cfg(test)]
mod tests;
