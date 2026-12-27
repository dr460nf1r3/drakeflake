//! The guided update, step by step.

use drakeflake_fleet::Finding;
use serde_json::{Value, json};

use crate::hub::guided::{Compared, GuidedMsg, LockChange, Step};
use crate::hub::{CommitResult, Outcome, Stop};
use crate::models::impact::impact_json;

#[derive(Debug, Default)]
enum State {
    #[default]
    Idle,
    Running(Step),
    Ready(Compared),
    Applied(CommitResult),
    Stopped(Step, Outcome),
    PutBack,
}

#[derive(Debug, Default)]
pub struct Guided {
    state: State,
    lock: Option<LockChange>,
    undo_failed: bool,
    /// The new kernel runs only after a restart.
    reboot: bool,
    stop: Option<Stop>,
}

impl Guided {
    pub fn handle(&mut self, message: GuidedMsg) {
        let running = matches!(self.state, State::Running(_));

        match message {
            GuidedMsg::At(step @ (Step::Update | Step::Apply)) => {
                self.state = State::Running(step);
                self.undo_failed = false;
                self.stop = None;
            }
            // Every run tells why it stopped, also one that is no guided update.
            GuidedMsg::Why(stop) if running => self.stop = Some(stop),
            GuidedMsg::Why(_) => {}
            // The run was started for a host that is not shown anymore.
            GuidedMsg::At(_) | GuidedMsg::Ready(_) | GuidedMsg::Applied(_) if !running => {
                log::debug!("dropping a step of a guided update for another host");
            }
            GuidedMsg::At(step) => self.state = State::Running(step),
            GuidedMsg::Locked(change) => {
                self.lock = Some(match self.lock.take() {
                    Some(earlier) => earlier.followed_by(change),
                    None => change,
                });
            }
            GuidedMsg::Ready(compared) => {
                self.reboot = matches!(&compared, Compared::Impact(impact) if impact.findings.contains(&Finding::Reboot));
                self.state = State::Ready(compared);
            }
            GuidedMsg::Applied(commit) => {
                self.state = State::Applied(commit);
                self.lock = None;
            }
            GuidedMsg::Stopped(outcome) => {
                if let State::Running(step) = self.state {
                    self.state = State::Stopped(step, outcome);
                }
            }
            GuidedMsg::PutBack(outcome) => {
                self.undo_failed = outcome == Outcome::Failed;

                if outcome.is_success() {
                    self.state = State::PutBack;
                    self.lock = None;
                }
            }
        }
    }

    /// The next update starts with a preview. What the last one did to the lock can still be undone.
    pub fn start_over(&mut self) {
        self.state = State::Idle;
        self.undo_failed = false;
    }

    /// What [`crate::hub::guided::put_back`] needs. It stays until the lock is put back.
    pub fn lock_change(&self) -> Option<LockChange> {
        self.lock.clone()
    }

    const fn commit(&self) -> &'static str {
        match &self.state {
            State::Applied(CommitResult::Committed) => "committed",
            State::Applied(CommitResult::Unchanged) => "unchanged",
            State::Applied(CommitResult::Off) => "off",
            State::Applied(CommitResult::NoRepository) => "no-repository",
            State::Applied(CommitResult::Failed) => "failed",
            State::Idle
            | State::Running(_)
            | State::Ready(_)
            | State::Stopped(_, _)
            | State::PutBack => "",
        }
    }

    pub fn json(&self) -> Value {
        let (state, step) = match &self.state {
            State::Idle => ("idle", ""),
            State::Running(step) => ("running", name(*step)),
            State::Ready(_) => ("ready", name(Step::Apply)),
            State::Applied(_) => ("applied", ""),
            State::Stopped(step, Outcome::Cancelled) => ("cancelled", name(*step)),
            State::Stopped(step, Outcome::Failed | Outcome::Succeeded) => ("failed", name(*step)),
            State::PutBack => ("put-back", ""),
        };

        let (impact, note) = match &self.state {
            State::Ready(Compared::Impact(impact)) => (impact_json(impact), ""),
            State::Ready(Compared::OtherHost) => (
                Value::Null,
                "The versions are only compared for the system this machine runs.",
            ),
            State::Ready(Compared::Unreadable) => (
                Value::Null,
                "The new system cannot be compared with the running one.",
            ),
            State::Idle
            | State::Running(_)
            | State::Applied(_)
            | State::Stopped(_, _)
            | State::PutBack => (Value::Null, ""),
        };

        json!({
            "state": state,
            "step": step,
            "impact": impact,
            "note": note,
            "commit": self.commit(),
            "reboot": self.reboot,
            "stop": self.stop.map_or("", Stop::as_str),
            "undo_failed": self.undo_failed,
            "can_put_back": self.lock.is_some(),
        })
    }
}

const fn name(step: Step) -> &'static str {
    match step {
        Step::Update => "update",
        Step::Build => "build",
        Step::Compare => "compare",
        Step::Apply => "apply",
        Step::Commit => "commit",
    }
}

#[cfg(test)]
mod tests;
