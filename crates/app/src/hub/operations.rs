mod operation;

use core::cell::Cell;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use drakeflake_exec::CancelToken;
use drakeflake_flake::Nix;
pub use operation::Operation;

use super::busy::as_own_change;
use super::console::Console;
use super::error::HubError;
use super::explain::{ExplainMsg, Failure, Unbuilt};
use super::ids::OperationId;
use super::impact::{ImpactMsg, running_system};
use super::pty::Pty;
use super::session::Session;
use super::{ChangesMsg, ConsoleMsg, Hub, Mailbox, Mailboxes, SystemMsg, lock, password};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Succeeded,
    Failed,
    Cancelled,
}

impl Outcome {
    pub const fn is_success(self) -> bool {
        matches!(self, Self::Succeeded)
    }

    pub fn then(self, next: impl FnOnce() -> Self) -> Self {
        if self.is_success() { next() } else { self }
    }
}

/// The failure is already on the Console, so the caller only stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Logged;

impl From<Logged> for Outcome {
    fn from(Logged: Logged) -> Self {
        Self::Failed
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reporting {
    Shown,
    Hidden,
}

struct Running {
    id: OperationId,
    cancel: CancelToken,
}

#[derive(Default)]
struct State {
    running: Option<Running>,
    last_id: OperationId,
}

#[derive(Default)]
pub struct Operations {
    state: Mutex<State>,
    pty: Pty,
    unbuilt: Unbuilt,
}

impl Operations {
    pub const fn pty(&self) -> &Pty {
        &self.pty
    }

    pub const fn unbuilt(&self) -> &Unbuilt {
        &self.unbuilt
    }

    pub fn is_running(&self) -> bool {
        lock(&self.state).running.is_some()
    }

    pub fn cancel(&self) -> bool {
        lock(&self.state).running.as_ref().is_some_and(|running| {
            running.cancel.cancel();
            true
        })
    }

    #[expect(
        clippy::significant_drop_tightening,
        reason = "posting under the lock keeps the order of the messages"
    )]
    fn begin(
        &self,
        system: &Mailbox<SystemMsg>,
        operation: Operation,
    ) -> Result<(OperationId, CancelToken), HubError> {
        let mut state = lock(&self.state);

        if state.running.is_some() {
            return Err(HubError::Busy);
        }

        state.last_id = state.last_id.next();
        let id = state.last_id;
        let cancel = CancelToken::new();

        state.running = Some(Running {
            id,
            cancel: cancel.clone(),
        });

        if operation.reporting() == Reporting::Shown {
            system.post(SystemMsg::Running(operation));
        }

        Ok((id, cancel))
    }

    #[expect(
        clippy::significant_drop_tightening,
        reason = "posting under the lock keeps the order of the messages"
    )]
    fn finish(&self, end: Ending<'_>) {
        let mut state = lock(&self.state);

        if state
            .running
            .as_ref()
            .is_some_and(|running| running.id == end.id)
        {
            state.running = None;
        }

        if end.reporting == Reporting::Shown {
            end.system.post(SystemMsg::Finished {
                outcome: end.outcome,
                backup: end.backup,
                commit: end.commit,
            });
        }
    }
}

struct Ending<'a> {
    id: OperationId,
    outcome: Outcome,
    backup: Option<PathBuf>,
    commit: Option<String>,
    reporting: Reporting,
    system: &'a Mailbox<SystemMsg>,
}

pub struct Exclusive {
    hub: Arc<Hub>,
    cancel: CancelToken,
    nix: Nix,
    backup: Cell<Option<PathBuf>>,
    commit: Cell<Option<String>>,
    failure: Failure,
}

impl Exclusive {
    pub const fn hub(&self) -> &Arc<Hub> {
        &self.hub
    }

    pub const fn nix(&self) -> &Nix {
        &self.nix
    }

    pub fn console(&self) -> &Console {
        self.hub.console()
    }

    pub fn session(&self) -> &Session {
        self.hub.session()
    }

    pub fn mail(&self) -> &Mailboxes {
        self.hub.mail()
    }

    pub fn pty(&self) -> &Pty {
        self.hub.operations().pty()
    }

    pub const fn failure(&self) -> &Failure {
        &self.failure
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.is_cancelled()
    }

    /// How a run ends that could not start its program. A cancel is no failure.
    pub fn stopped_early(&self) -> Outcome {
        if self.is_cancelled() {
            Outcome::Cancelled
        } else {
            Outcome::Failed
        }
    }

    pub fn record_backup(&self, file: PathBuf) {
        self.backup.set(Some(file));
    }

    pub fn record_commit(&self, summary: String) {
        self.commit.set(Some(summary));
    }

    #[cfg(test)]
    pub fn detached(hub: &Arc<Hub>) -> Self {
        Self::detached_as(hub, Operation::Apply)
    }

    /// As a run of `operation` that nothing started.
    #[cfg(test)]
    pub fn detached_as(hub: &Arc<Hub>, operation: Operation) -> Self {
        Self {
            hub: Arc::clone(hub),
            cancel: CancelToken::new(),
            nix: hub.nix(),
            backup: Cell::default(),
            commit: Cell::default(),
            failure: Failure::new(hub, operation),
        }
    }

    #[cfg(test)]
    pub fn backup_for_test(&self) -> Option<PathBuf> {
        let backup = self.backup.take();
        self.backup.set(backup.clone());
        backup
    }

    #[cfg(test)]
    pub fn request_cancel(&self) {
        self.cancel.cancel();
    }

    #[cfg(test)]
    pub fn cancel_token(&self) -> CancelToken {
        self.cancel.clone()
    }
}

/// Owns the run so that a panicking job still ends the operation when the closure unwinds.
struct Finish {
    run: Exclusive,
    id: OperationId,
    outcome: Outcome,
    reporting: Reporting,
}

impl Finish {
    const fn complete(&mut self, outcome: Outcome) {
        self.outcome = outcome;
    }
}

impl Drop for Finish {
    fn drop(&mut self) {
        let outcome = core::mem::replace(&mut self.outcome, Outcome::Failed);
        let hub = &self.run.hub;

        hub.mail()
            .changes
            .post(ChangesMsg::Impact(ImpactMsg::Runs(running_system())));

        hub.operations().finish(Ending {
            id: self.id,
            outcome,
            backup: self.run.backup.take(),
            commit: self.run.commit.take(),
            reporting: self.reporting,
            system: &hub.mail().system,
        });
    }
}

pub fn start(
    hub: &Arc<Hub>,
    operation: Operation,
    job: impl FnOnce(&Exclusive) -> Outcome + Send + 'static,
) -> Result<(), HubError> {
    let (id, cancel) = hub.operations().begin(&hub.mail().system, operation)?;
    let name = operation.name();
    let reporting = operation.reporting();

    log::debug!("{name}: started");

    if reporting == Reporting::Shown {
        hub.mail().console.post(ConsoleMsg::HomeConflict(None));
        hub.mail()
            .console
            .post(ConsoleMsg::Explain(ExplainMsg::Run(None)));
    }

    let mut finish = Finish {
        run: Exclusive {
            hub: Arc::clone(hub),
            nix: hub.nix_with(cancel.clone()),
            cancel,
            backup: Cell::default(),
            commit: Cell::default(),
            failure: Failure::new(hub, operation),
        },
        id,
        outcome: Outcome::Failed,
        reporting,
    };

    super::launch(hub, name, move |_| {
        let outcome =
            as_own_change(|| password::watched(&finish.run.mail().system, || job(&finish.run)));

        if outcome == Outcome::Failed {
            finish.run.explain_failure();
        }

        finish.complete(outcome);

        match outcome {
            Outcome::Succeeded => log::info!("{name}: finished"),
            Outcome::Cancelled => log::info!("{name}: cancelled"),
            Outcome::Failed => log::error!("{name}: failed"),
        }
    });

    Ok(())
}

#[cfg(test)]
mod tests;
