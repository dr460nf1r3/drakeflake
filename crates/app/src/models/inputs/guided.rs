//! The guided update, step by step.

use drakeflake_fleet::{Cut, NotComparable, Review};
use serde_json::{Value, json};

use crate::hub::guided::{GuidedMsg, LockChange, Step};
use crate::hub::{FileInGit, Outcome};

#[derive(Debug, Default)]
enum State {
    #[default]
    Idle,
    Running(Step),
    Ready(Option<Review>),
    Applied(FileInGit),
    Stopped(Step, Outcome),
    PutBack,
}

#[derive(Debug, Default)]
pub struct Guided {
    state: State,
    lock: Option<LockChange>,
}

impl Guided {
    pub fn handle(&mut self, message: GuidedMsg) {
        match message {
            GuidedMsg::At(step) => self.state = State::Running(step),
            GuidedMsg::Locked(change) => {
                self.lock = Some(match self.lock.take() {
                    Some(earlier) => earlier.followed_by(change),
                    None => change,
                });
            }
            GuidedMsg::Ready(changes) => self.state = State::Ready(changes),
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
    }

    /// What [`crate::hub::Hub::put_lock_back`] needs. It stays until the lock is put back.
    pub fn lock_change(&self) -> Option<LockChange> {
        self.lock.clone()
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

        let (changes, cut, note) = match &self.state {
            State::Ready(changes) => compared(changes.as_ref()),
            State::Idle
            | State::Running(_)
            | State::Applied(_)
            | State::Stopped(_, _)
            | State::PutBack => (Vec::new(), false, String::new()),
        };

        json!({
            "state": state,
            "step": step,
            "changes": changes,
            "cut": cut,
            "note": note,
            "committed": matches!(self.state, State::Applied(FileInGit::Committed)),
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

fn compared(changes: Option<&Review>) -> (Vec<String>, bool, String) {
    let note = match changes {
        Some(Review::Changes { lines, cut }) => {
            return (lines.clone(), *cut == Cut::AtLimit, String::new());
        }
        Some(Review::NotComparable(NotComparable::Nix(error))) => error.clone(),
        Some(
            Review::NotComparable(
                NotComparable::RunningUnknown
                | NotComparable::RunningElsewhere
                | NotComparable::BuiltElsewhere(_)
                | NotComparable::BuiltMissing,
            )
            | Review::BuildFailed
            | Review::NotBuilt,
        ) => "The new system cannot be compared with the running one.".to_owned(),
        None => "The versions are only compared for the system this machine runs.".to_owned(),
    };

    (Vec::new(), false, note)
}

#[cfg(test)]
mod tests;
