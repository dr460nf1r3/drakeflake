//! From an update of flake.lock to the new system, stopping at the first problem.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_flake::Target;
use drakeflake_flake::lock::Inputs;
use drakeflake_fleet::{BuiltOn, Review, ReviewSystems, StorePath, review};

use super::commit::{CommitResult, commit_lock};
use super::generations::CURRENT_SYSTEM;
use super::operations::{Exclusive, Outcome, Reporting};
use super::preview::is_this_machine;
use super::system::System;
use super::{Hub, HubError, InputsMsg, Mode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Update,
    Build,
    Compare,
    Apply,
    Commit,
}

/// What an update did to flake.lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockChange {
    before: String,
    after: String,
}

impl LockChange {
    pub const fn of(before: String, after: String) -> Self {
        Self { before, after }
    }

    /// A second update still goes back to the lock from before the first one.
    pub fn followed_by(self, next: Self) -> Self {
        if self.after == next.before {
            Self::of(self.before, next.after)
        } else {
            next
        }
    }
}

#[derive(Debug)]
pub enum GuidedMsg {
    At(Step),
    Locked(LockChange),
    /// Built. `None` for a host that is not this machine.
    Ready(Option<Review>),
    Applied(CommitResult),
    Stopped(Outcome),
    PutBack(Outcome),
}

impl Exclusive {
    fn update_and_build(&self, target: &Target, dir: &Path) -> Outcome {
        let lock = dir.join("flake.lock");
        let before = std::fs::read_to_string(&lock).unwrap_or_default();

        self.tell(GuidedMsg::At(Step::Update));
        let updated = self.update_lock(dir, Inputs::All);

        // An update that Nix only did in part changed the file too.
        let after = std::fs::read_to_string(&lock).unwrap_or_default();

        if !before.is_empty() && after != before {
            self.tell(GuidedMsg::Locked(LockChange::of(before, after)));
        }

        if !updated.is_success() {
            return updated;
        }

        self.tell(GuidedMsg::At(Step::Build));
        let installable = format!("{}#{}", target.flake.trim(), target.host);

        let built = match self.build(&installable, System::from(target.kind), dir) {
            Ok(built) => built,
            Err(failed) => return failed,
        };

        self.tell(GuidedMsg::At(Step::Compare));
        let changes =
            is_this_machine(self.nix(), target).then(|| self.compare_built_system(&built));

        if self.is_cancelled() {
            return Outcome::Cancelled;
        }

        self.tell(GuidedMsg::Ready(changes));
        Outcome::Succeeded
    }

    fn compare_built_system(&self, built: &Path) -> Review {
        let running = Path::new(CURRENT_SYSTEM)
            .canonicalize()
            .ok()
            .and_then(|path| path.to_string_lossy().parse().ok());

        built
            .to_string_lossy()
            .parse::<StorePath>()
            .map_or(Review::NotBuilt, |system| {
                review(
                    self.nix().context(),
                    Path::new("/"),
                    &ReviewSystems {
                        running: running.as_ref(),
                        built: &system,
                        built_on: BuiltOn::ThisMachine,
                        here: &|path| Path::new(path.as_str()).exists(),
                    },
                )
            })
    }

    fn apply_and_commit(&self, target: &Target, dir: &Path, mode: Mode) -> Outcome {
        self.tell(GuidedMsg::At(Step::Apply));
        let applied = self.rebuild(target, mode);

        if !applied.is_success() {
            return applied;
        }

        self.tell(GuidedMsg::At(Step::Commit));
        self.tell(GuidedMsg::Applied(commit_lock(self, dir)));
        Outcome::Succeeded
    }

    fn put_lock_back(&self, dir: &Path, change: &LockChange) -> Outcome {
        let lock = dir.join("flake.lock");

        let edited = || io::Error::other("it was changed again since the update");
        let result = std::fs::read_to_string(&lock)
            .and_then(|now| (now == change.after).then_some(()).ok_or_else(edited))
            .and_then(|()| self.replace_lock(dir, &change.before));

        match result {
            Ok(outcome) => {
                if outcome.is_success() {
                    self.console().log("flake.lock is as before the update.");
                }

                outcome
            }
            Err(error) => {
                self.console()
                    .error(format!("flake.lock was not put back: {error}"));
                Outcome::Failed
            }
        }
    }

    fn tell(&self, message: GuidedMsg) {
        self.mail().inputs.post(InputsMsg::Guided(message));
    }
}

/// Changes flake.lock and builds, but does not touch the running system.
pub fn prepare(hub: &Arc<Hub>) -> Result<(), HubError> {
    run(hub, "guided-update", |run, target, dir| {
        run.update_and_build(target, dir)
    })
}

pub fn apply(hub: &Arc<Hub>, mode: Mode) -> Result<(), HubError> {
    run(hub, "guided-apply", move |run, target, dir| {
        run.apply_and_commit(target, dir, mode)
    })
}

pub fn put_back(hub: &Arc<Hub>, change: LockChange) -> Result<(), HubError> {
    let (_, dir) = local(hub)?;

    hub.spawn_exclusive("undo-update", Reporting::Shown, move |run| {
        let outcome = run.put_lock_back(&dir, &change);
        run.tell(GuidedMsg::PutBack(outcome));
        outcome
    })
}

fn run(
    hub: &Arc<Hub>,
    name: &'static str,
    job: impl FnOnce(&Exclusive, &Target, &Path) -> Outcome + Send + 'static,
) -> Result<(), HubError> {
    let (target, dir) = local(hub)?;

    hub.spawn_exclusive(name, Reporting::Shown, move |run| {
        let outcome = job(run, &target, &dir);

        if !outcome.is_success() {
            run.tell(GuidedMsg::Stopped(outcome));
        }

        outcome
    })
}

fn local(hub: &Hub) -> Result<(Target, PathBuf), HubError> {
    let target = hub.target().ok_or(HubError::NoTarget)?;
    let dir = target.local_dir().ok_or(HubError::NoLocalFlake)?;
    Ok((target, dir))
}

#[cfg(test)]
mod tests;
