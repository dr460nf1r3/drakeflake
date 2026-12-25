//! What a job on another thread knows, and the one way it posts what it found.

use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_flake::{Nix, Target};

use super::ids::{LoadGeneration, TargetEpoch};
use super::session::SessionState;
use super::{Hub, Mailboxes};

pub struct Job {
    pub hub: Arc<Hub>,
    pub nix: Nix,
    /// That of the moment the job began.
    pub target: Option<Target>,
    pub generation: LoadGeneration,
    pub token: CancelToken,
    pub tie: Tie,
}

/// What ends the interest in the answers of a job.
pub enum Tie {
    /// Another load, also of the same target.
    Load,
    /// Another flake or host.
    Target(TargetEpoch),
    Nothing,
}

impl Job {
    /// Cancelled by the next load, and only heard until then.
    pub fn of_load(hub: &Arc<Hub>) -> Self {
        Self::new(hub, |state| (Tie::Load, state.load.child()))
    }

    /// Cancelled by the next load, but heard until another target loads.
    pub fn of_target(hub: &Arc<Hub>) -> Self {
        Self::new(hub, |state| {
            (Tie::Target(state.target_epoch), state.load.child())
        })
    }

    /// Goes on over a reload, since nobody asks again, but only heard until another target loads.
    pub fn told_of_target(hub: &Arc<Hub>) -> Self {
        Self::new(hub, |state| {
            (Tie::Target(state.target_epoch), hub.background.child())
        })
    }

    /// Goes on over every load.
    pub fn of_nothing(hub: &Arc<Hub>) -> Self {
        Self::new(hub, |_| (Tie::Nothing, hub.background.child()))
    }

    fn new(hub: &Arc<Hub>, tie: impl FnOnce(&SessionState) -> (Tie, CancelToken)) -> Self {
        hub.session().read(|state| {
            let (tie, token) = tie(state);

            Self {
                hub: Arc::clone(hub),
                nix: hub.nix_with(token.clone()),
                target: state.target.clone(),
                generation: state.generation,
                token,
                tie,
            }
        })
    }

    /// Checks and posts in one step. A load begins only after it, so its resets always follow the
    /// answers about the load before.
    pub fn post(&self, post: impl FnOnce(&Mailboxes)) {
        let session = self.hub.session();
        let post = || post(self.hub.mail());

        let heard = match self.tie {
            Tie::Load => session.post_if_current(self.generation, post),
            Tie::Target(epoch) => session.post_if_same_target(epoch, post),
            Tie::Nothing => {
                post();
                true
            }
        };

        if !heard {
            log::debug!("an answer about the previous load is dropped");
        }
    }
}
