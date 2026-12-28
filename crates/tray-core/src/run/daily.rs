//! A check that is too expensive to run each time its result is read, usually once a day. The result
//! is read more often, because the pages of the app change it too.

use core::time::Duration;
use std::time::SystemTime;

use drakeflake_config::Config;
use drakeflake_flake::Nix;

use super::FIRST_CHECK;
use crate::pulls::Ask;
use crate::worker::{Poll, Worker};

const READ_EVERY: Duration = Duration::from_mins(5);
pub const DAY: Duration = Duration::from_hours(24);

#[derive(Debug, Default)]
pub struct Checked<S> {
    pub state: S,
    /// The title and text of a notification.
    pub news: Option<(String, String)>,
    /// Whether the expensive part ran, also without success.
    pub tried: bool,
}

/// A job without an answer leaves the shown state as it is.
pub struct Daily<S> {
    nix: Nix,
    name: &'static str,
    every: fn(&Config) -> Duration,
    job: fn(&Nix, &Config, Ask) -> Option<Checked<S>>,
    running: Option<Worker<Option<Checked<S>>>>,
    last: Option<SystemTime>,
    tried: Option<SystemTime>,
}

impl<S: Default + PartialEq + Send + 'static> Daily<S> {
    pub fn new(
        nix: &Nix,
        name: &'static str,
        every: fn(&Config) -> Duration,
        job: fn(&Nix, &Config, Ask) -> Option<Checked<S>>,
    ) -> Self {
        Self {
            nix: nix.clone(),
            name,
            every,
            job,
            running: None,
            last: None,
            tried: None,
        }
    }

    pub const fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// `None` while the check is off.
    pub fn next(&self, on: bool, started: SystemTime, now: SystemTime) -> Option<SystemTime> {
        on.then(|| {
            self.last.map_or_else(
                || started.min(now) + FIRST_CHECK,
                |at| at.min(now) + READ_EVERY,
            )
        })
    }

    /// Starts a round when one is due and takes a finished one. `true` when `shown` changed.
    pub fn step(
        &mut self,
        config: &Config,
        next: Option<SystemTime>,
        shown: &mut S,
        notify: &impl Fn(&str, &str),
    ) -> bool {
        let Some(next) = next else {
            self.cancel();
            self.running = None;
            return replace(shown, S::default());
        };

        let now = SystemTime::now();

        if now >= next && self.running.is_none() {
            let ask = self.may_ask(now, (self.every)(config));
            let config = config.clone();
            let job = self.job;

            self.last = Some(now);
            self.running = Some(Worker::named(self.name, &self.nix, move |nix| {
                job(nix, &config, ask)
            }));
        }

        let Checked { state, news, tried } = match self.running.as_ref().map(Worker::poll) {
            None | Some(Poll::Running) => return false,
            Some(Poll::Done(Some(checked))) => checked,
            Some(Poll::Done(None)) => {
                self.running = None;
                return false;
            }
            Some(Poll::Lost) => {
                self.running = None;
                self.tried = Some(now);
                drakeflake_log::warn!("{} stopped without a result", self.name);
                return false;
            }
        };

        self.running = None;

        if tried {
            self.tried = Some(now);
        }

        if let Some((title, text)) = news {
            notify(&title, &text);
        }

        replace(shown, state)
    }

    /// A failed check leaves an old result, so the interval also counts from the last try.
    fn may_ask(&self, now: SystemTime, every: Duration) -> Ask {
        match self.tried {
            Some(at) if now < at.min(now) + every => Ask::Never,
            Some(_) | None => Ask::WhenDue,
        }
    }

    pub fn cancel(&self) {
        if let Some(worker) = &self.running {
            worker.cancel();
        }
    }
}

fn replace<S>(shown: &mut S, state: S) -> bool
where
    S: PartialEq,
{
    let changed = *shown != state;
    *shown = state;
    changed
}

#[cfg(test)]
mod tests;
