mod located;
mod worker;

use std::sync::Mutex;

use drakeflake_exec::CancelToken;
use drakeflake_render::PackageAttr;
pub use located::{Located, Locations};
pub use worker::{Job, Worker};

use super::ids::{ReloadNumber, SearchNumber, Sequence};
use super::values::ValueRequest;
use super::{CheckRequest, lock, package_policy, values};

pub struct Evaluation {
    values: Worker<ValueRequest>,
    checks: Worker<CheckRequest>,
    packages: Worker<PackageAttr>,
    /// Packages staged together are asked for together.
    policies: Worker<Vec<PackageAttr>>,
    search: Sequence,
    reloads: Mutex<Reloads>,
    located: Located,
}

#[derive(Default)]
struct Reloads {
    number: ReloadNumber,
    token: CancelToken,
}

impl Default for Evaluation {
    fn default() -> Self {
        Self {
            values: Worker::new("values", values::answer_values),
            checks: Worker::new("checks", values::answer_checks),
            packages: Worker::new("package", values::answer_packages),
            policies: Worker::new("package-policy", package_policy::answer),
            search: Sequence::default(),
            reloads: Mutex::default(),
            located: Located::default(),
        }
    }
}

impl Evaluation {
    pub const fn located(&self) -> &Located {
        &self.located
    }

    pub const fn values(&self) -> &Worker<ValueRequest> {
        &self.values
    }

    pub const fn checks(&self) -> &Worker<CheckRequest> {
        &self.checks
    }

    pub const fn packages(&self) -> &Worker<PackageAttr> {
        &self.packages
    }

    pub const fn policies(&self) -> &Worker<Vec<PackageAttr>> {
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
