//! The end of a failed run as facts for a card. The page has the text and the buttons for each key.

mod explained;
mod failure;
mod places;
#[cfg(test)]
mod tests;
mod trace;
mod unbuilt;

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_exec::Context;
use drakeflake_explain::{Cause, explain};
use drakeflake_flake::{FlakeError, Target};
use drakeflake_state::ManagedState;
pub use explained::Explained;
pub use failure::Failure;
pub use trace::{show_unit_log, trace};
pub use unbuilt::Unbuilt;

use super::editor::Location;
use super::operations::Exclusive;
use super::session::Session;
use super::{ConsoleMsg, Reply, package_policy};

/// What the button "Try Again" reads instead of a rebuild mode after a failed load.
const LOAD: &str = "load";

#[derive(Debug)]
pub enum ExplainMsg {
    /// `None` when the next operation starts.
    Run(Option<Box<Explained>>),
    /// `None` when the next load starts.
    Load(Option<Box<Explained>>),
    /// `None` when the configuration evaluates by now.
    Trace(Reply<Option<Vec<Location>>, FlakeError>),
}

/// What the facts of an error are compared with.
pub struct Surroundings<'a> {
    exec: &'a Context,
    flake_dir: Option<PathBuf>,
    /// The saved settings with the staged ones.
    plan: Arc<ManagedState>,
    managed_file: Option<PathBuf>,
}

impl<'a> Surroundings<'a> {
    pub fn new(session: &Session, exec: &'a Context, flake_dir: Option<PathBuf>) -> Self {
        Self {
            exec,
            flake_dir,
            plan: session.staged_plan(),
            managed_file: session.managed_file().ok(),
        }
    }
}

impl Exclusive {
    /// Runs before the operation ends, since nixpkgs has to be asked about a refused package.
    pub(super) fn explain_failure(&self) {
        let failure = self.failure();

        let Some(cause) = failure.cause.take().filter(|_| !self.is_cancelled()) else {
            return;
        };

        // A save starts a load, and until that ends only the last target is known.
        let target = self
            .session()
            .read(|state| state.target.clone().or_else(|| state.last_target.clone()));

        let around = Surroundings::new(
            self.session(),
            self.nix().context(),
            target.as_ref().and_then(Target::local_dir),
        );

        let mut found = Explained::new(cause.clone(), &around);

        if let Some(mode) = failure.mode.get() {
            mode.verb().clone_into(&mut found.retry);
        }

        if let Some(target) = &target
            && matches!(cause, Cause::Recursion { at: _ })
        {
            let unbuilt = self.hub().operations().unbuilt();
            let names = unbuilt.options(target, &around.plan);
            found.names = names.iter().map(ToString::to_string).collect();
        }

        if let Some(target) = &target
            && let Cause::Refused {
                package,
                refusal: _,
            } = &cause
        {
            found.problem =
                package_policy::problem_of(self.nix(), target, &found.packages, package);
        }

        failure.job.post(|mail| {
            mail.console
                .post(ConsoleMsg::Explain(ExplainMsg::Run(Some(Box::new(found)))));
        });
    }
}

/// For a load, which nobody waits for on the Console.
pub(super) fn of_load(output: Option<&str>, around: &Surroundings<'_>) -> Option<ConsoleMsg> {
    let mut found = Explained::new(explain(output?)?, around);
    LOAD.clone_into(&mut found.retry);

    Some(ConsoleMsg::Explain(ExplainMsg::Load(Some(Box::new(found)))))
}

/// The page already shows the text of the error, so an unknown one adds nothing.
pub(super) fn of_check(output: &str, around: &Surroundings<'_>) -> Option<Box<Explained>> {
    let cause = explain(output)?;

    (!matches!(cause, Cause::Unknown { lines: _ })).then(|| Box::new(Explained::new(cause, around)))
}
