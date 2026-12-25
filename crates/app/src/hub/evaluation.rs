mod located;

use core::time::Duration;
use std::sync::{Mutex, mpsc};

use drakeflake_exec::CancelToken;
use drakeflake_render::{OptionName, PackageAttr};
pub use located::{Located, Locations};

use super::ids::{HomeEpoch, LoadGeneration, ReloadNumber, SearchNumber, Sequence};
use super::package_policy::PolicyRequest;
use super::{CheckRequest, lock};

pub const WORKER_IDLE: Duration = Duration::from_secs(60);

pub struct Queue<T> {
    sender: Mutex<Option<mpsc::Sender<T>>>,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self {
            sender: Mutex::new(None),
        }
    }
}

impl<T> Queue<T> {
    #[expect(
        clippy::significant_drop_tightening,
        reason = "the slot stays locked until the new worker is registered"
    )]
    #[must_use = "without the receiver nobody evaluates the request"]
    pub fn send_or_start(&self, item: T) -> Option<mpsc::Receiver<T>> {
        let mut slot = lock(&self.sender);

        let item = match slot.as_ref() {
            Some(sender) => match sender.send(item) {
                Ok(()) => return None,
                Err(mpsc::SendError(item)) => {
                    log::debug!("the worker is gone, starting a new one");
                    item
                }
            },
            None => item,
        };

        let (sender, receiver) = mpsc::channel();

        sender.send(item).ok();
        *slot = Some(sender);
        Some(receiver)
    }

    /// Ends the worker after `idle` without an item.
    pub fn next(&self, receiver: &mpsc::Receiver<T>, idle: Duration) -> Option<T> {
        match receiver.recv_timeout(idle) {
            Ok(item) => Some(item),
            Err(mpsc::RecvTimeoutError::Timeout) => self.retire(receiver),
            Err(mpsc::RecvTimeoutError::Disconnected) => None,
        }
    }

    /// An item sent between the timeout and this call is returned for the worker to handle.
    pub fn retire(&self, receiver: &mpsc::Receiver<T>) -> Option<T> {
        let mut slot = lock(&self.sender);
        let item = receiver.try_recv().ok();

        if item.is_none() {
            *slot = None;
        }

        item
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValueRequest {
    pub generation: LoadGeneration,
    pub epoch: HomeEpoch,
    pub name: OptionName,
}

pub struct CheckJob {
    pub generation: LoadGeneration,
    pub request: CheckRequest,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageRequest {
    pub generation: LoadGeneration,
    pub attr: PackageAttr,
}

#[derive(Default)]
pub struct Evaluation {
    values: Queue<ValueRequest>,
    checks: Queue<CheckJob>,
    packages: Queue<PackageRequest>,
    policies: Queue<PolicyRequest>,
    search: Sequence,
    reloads: Mutex<Reloads>,
    located: Located,
}

#[derive(Default)]
struct Reloads {
    number: ReloadNumber,
    token: CancelToken,
}

impl Evaluation {
    pub const fn located(&self) -> &Located {
        &self.located
    }

    pub const fn values(&self) -> &Queue<ValueRequest> {
        &self.values
    }

    pub const fn checks(&self) -> &Queue<CheckJob> {
        &self.checks
    }

    pub const fn packages(&self) -> &Queue<PackageRequest> {
        &self.packages
    }

    pub const fn policies(&self) -> &Queue<PolicyRequest> {
        &self.policies
    }

    pub fn next_search(&self) -> SearchNumber {
        SearchNumber::issue(&self.search)
    }

    pub fn search_is_current(&self, number: SearchNumber) -> bool {
        number.is_latest(&self.search)
    }

    pub fn begin_reload(&self, token: CancelToken) -> ReloadNumber {
        let mut reloads = lock(&self.reloads);
        reloads.number = reloads.number.next();
        core::mem::replace(&mut reloads.token, token).cancel();
        reloads.number
    }

    pub fn reload_is_current(&self, number: ReloadNumber) -> bool {
        lock(&self.reloads).number == number
    }

    pub fn while_reload_is<R>(&self, number: ReloadNumber, then: impl FnOnce() -> R) -> Option<R> {
        let reloads = lock(&self.reloads);

        (reloads.number == number).then(then)
    }
}

#[cfg(test)]
mod tests;
