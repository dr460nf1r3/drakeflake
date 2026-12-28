//! The tray's check of the tracked pull requests with `check = "app_tray"`.

use std::time::{SystemTime, UNIX_EPOCH};

use drakeflake_config::{Config, PullRequests, SavedTarget, TargetName};
use drakeflake_exec::Context;
use drakeflake_flake::Nix;
use drakeflake_pulls::{Arrival, Board, Closed, Github, Login, PullsError, Store};

use crate::run::daily::Checked;

/// A notification names this many pull requests, and the menu as many.
const SHOWN: usize = 6;

/// Whether a round may ask GitHub, or only reads what is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    WhenDue,
    Never,
}

/// Whether a round marks what it found as told. Only the tray sends notifications.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum News {
    Take,
    Leave,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Task {
    pub ask: Ask,
    pub news: News,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PullsState {
    /// What the next update brings.
    pub(crate) waiting: Vec<Arrival>,
}

#[derive(Debug, Default)]
pub struct Round {
    pub state: PullsState,
    /// The part of `state` nobody was told about yet.
    pub news: Vec<Arrival>,
    pub asked: bool,
    pub failure: Option<String>,
}

impl Round {
    /// `name` tells the flakes apart when several are saved. Two targets of one flake share its list.
    fn add(&mut self, name: Option<&TargetName>, round: Self) {
        let named = |arrival: Arrival| match name {
            Some(name) => Arrival {
                input: format!("{} of {name}", arrival.input),
                ..arrival
            },
            None => arrival,
        };

        self.state
            .waiting
            .extend(round.state.waiting.into_iter().map(named));
        self.news.extend(round.news.into_iter().map(named));
        self.asked |= round.asked;
        self.failure = self.failure.take().or(round.failure);
    }
}

impl PullsState {
    #[must_use = "this only tells whether the tray should ask for attention"]
    pub const fn needs_attention(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Lines for the menu and the tooltip.
    #[must_use = "this only builds the notes"]
    pub fn notes(&self) -> Vec<String> {
        shown(&self.waiting, |it| {
            format!("Pull request {}: update {} to get it", it.pull, it.input)
        })
    }
}

/// One notification for all of `news`.
pub fn check_pulls(nix: &Nix, config: &Config, ask: Ask) -> Option<Checked<PullsState>> {
    let news = News::Take;

    match check_round(nix.context(), config, Task { ask, news }) {
        Ok(round) => {
            if let Some(failure) = round.failure {
                drakeflake_log::warn!("pull requests not checked: {failure}");
            }

            Some(Checked {
                state: round.state,
                news: notification(&round.news),
                tried: round.asked,
            })
        }
        Err(error) => {
            drakeflake_log::warn!("pull requests not read: {error}");
            None
        }
    }
}

fn notification(news: &[Arrival]) -> Option<(String, String)> {
    match news {
        [] => None,
        [only] => Some((
            format!("{} reached {}", only.pull, only.branch),
            format!("Your next update of {} brings it.", only.input),
        )),
        several => Some((
            format!("{} pull requests are ready", several.len()),
            shown(several, |it| format!("{} reached {}", it.pull, it.branch)).join("\n"),
        )),
    }
}

/// Nothing is read or sent for a flake without tracked pull requests.
pub fn check_round(exec: &Context, config: &Config, task: Task) -> Result<Round, PullsError> {
    let store = Store::user().map_err(PullsError::NoState)?;

    let mut all = Round::default();
    let mut failure = None;
    let mut read = false;

    for (name, target) in config.targets.for_tray() {
        match round_in(store.clone(), exec, target, &config.pull_requests, task) {
            Ok(round) => {
                read = true;
                all.add(name, round);
            }
            Err(error) => {
                if !matches!(error, PullsError::NotLocal) {
                    drakeflake_log::warn!("pull requests of {} not read: {error}", target.name);
                }

                failure = Some(error);
            }
        }
    }

    match failure {
        Some(error) if !read => Err(error),
        Some(_) | None => Ok(all),
    }
}

fn round_in(
    store: Store,
    exec: &Context,
    target: &SavedTarget,
    settings: &PullRequests,
    task: Task,
) -> Result<Round, PullsError> {
    let flake = &target.nix.flake_path;
    let dir = drakeflake_flake::local_flake_dir(flake).ok_or(PullsError::NotLocal)?;

    if store
        .load(&dir.to_string_lossy())
        .map_err(PullsError::Store)?
        .pulls
        .is_empty()
    {
        return Ok(Round::default());
    }

    let local = drakeflake_flake::local_hostname(exec);
    let host = target
        .nix
        .host
        .as_ref()
        .map_or(local.as_deref(), |host| Some(host.as_str()));

    let board = Board::open(store, flake, host, exec)?;
    let mut round = Round::default();

    if task.ask == Ask::WhenDue && is_due(&board, settings)? {
        let login = login(exec, settings);
        let (checked, _) = board.check(Github::new(exec, &login), Closed::Skip, now())?;

        round.asked = true;
        round.failure = checked.stopped.map(|error| error.to_string());

        if let Some(problem) = checked.login_problem {
            drakeflake_log::warn!("{problem}");
        }

        for (repo, number, error) in checked.failed {
            drakeflake_log::warn!("{repo}#{number} not checked: {error}");
        }
    }

    if task.news == News::Take {
        round.news = board.announce()?;
    }

    round.state.waiting = board
        .load()?
        .pulls
        .iter()
        .filter_map(|pull| pull.arrival(board.sources().facts(pull)?))
        .collect();

    Ok(round)
}

fn is_due(board: &Board, settings: &PullRequests) -> Result<bool, PullsError> {
    let oldest = now().saturating_sub_unsigned(settings.every().as_secs());

    Ok(board.sources().any_due(&board.load()?.pulls, oldest))
}

fn login(exec: &Context, settings: &PullRequests) -> Login {
    if settings.github_login {
        Login::github_cli(exec)
    } else {
        Login::anonymous()
    }
}

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_secs()).ok())
        .unwrap_or_default()
}

fn shown(arrivals: &[Arrival], line: impl Fn(&Arrival) -> String) -> Vec<String> {
    let more = arrivals.len().saturating_sub(SHOWN);

    arrivals
        .iter()
        .take(SHOWN)
        .map(line)
        .chain((more > 0).then(|| format!("and {more} more pull requests")))
        .collect()
}

#[cfg(test)]
mod tests;
