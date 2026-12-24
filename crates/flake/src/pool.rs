//! Urgent work gets free slots before other work, so quick results the UI needs are not stuck behind long bulk evaluations.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard, PoisonError};

use drakeflake_exec::{ExecError, POLL_INTERVAL};

use crate::nix::Nix;

/// Whole-configuration evals take 1 to 3 GiB each. Only half of the free memory is planned with, which covers the larger ones.
const EVAL_MEMORY_KIB: u64 = 2 * 1024 * 1024;
const MAX_EVAL_JOBS: usize = 8;
/// For macOS, which has no `/proc/meminfo`.
const UNMEASURED_EVAL_JOBS: usize = 2;
const MAX_CONFIGURED_EVAL_JOBS: usize = 64;

static EVAL_SLOTS: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());
/// Relaxed: it orders nothing, and a waiter that reads a stale count checks again on its next poll.
static URGENT_WAITING: AtomicUsize = AtomicUsize::new(0);
/// Relaxed: it only keeps the same limit from being logged twice.
static LOGGED_LIMIT: AtomicUsize = AtomicUsize::new(0);
/// Read once, so a bad value is reported once and not on every evaluation.
static CONFIGURED_JOBS: LazyLock<Option<usize>> = LazyLock::new(|| {
    let value = std::env::var("DRAKEFLAKE_EVAL_JOBS").ok()?;
    let jobs = configured_jobs(&value);

    if jobs.is_none() {
        log::warn!("ignoring DRAKEFLAKE_EVAL_JOBS={value:?}: not a positive number");
    }

    jobs
});

/// Created on the thread that starts the work: an urgent priority counts as waiting right away, so work started later cannot take the slots first.
#[derive(Debug)]
pub struct Priority(Urgency);

/// The waiter is taken by the first slot request, so it counts only until then.
#[derive(Debug)]
enum Urgency {
    Normal,
    Urgent(Mutex<Option<UrgentWaiter>>),
}

impl Priority {
    #[must_use = "the priority is only built, nothing is applied"]
    pub fn urgent() -> Self {
        Self(Urgency::Urgent(Mutex::new(Some(UrgentWaiter::register()))))
    }

    #[must_use = "the priority is only built, nothing is applied"]
    pub const fn normal() -> Self {
        Self(Urgency::Normal)
    }

    #[must_use = "only reads the urgency"]
    pub const fn is_urgent(&self) -> bool {
        matches!(self.0, Urgency::Urgent(_))
    }

    #[must_use = "the priority is only built"]
    pub fn handed_on(&self) -> Self {
        match self.0 {
            Urgency::Urgent(_) => Self::urgent(),
            Urgency::Normal => Self::normal(),
        }
    }

    pub fn release(&self) {
        drop(self.take_pending());
    }

    fn take_pending(&self) -> Option<UrgentWaiter> {
        match &self.0 {
            Urgency::Urgent(pending) => lock(pending).take(),
            Urgency::Normal => None,
        }
    }
}

pub struct EvalSlot;

impl Drop for EvalSlot {
    fn drop(&mut self) {
        let (used, freed) = &EVAL_SLOTS;
        {
            let mut used = lock(used);
            *used = used.saturating_sub(1);
        }

        // Waiters differ in urgency: let each check whether it may go.
        freed.notify_all();
    }
}

#[derive(Debug)]
struct UrgentWaiter;

impl UrgentWaiter {
    fn register() -> Self {
        URGENT_WAITING.fetch_add(1, Ordering::Relaxed);
        Self
    }
}

impl Drop for UrgentWaiter {
    fn drop(&mut self) {
        URGENT_WAITING.fetch_sub(1, Ordering::Relaxed);
    }
}

pub fn with_eval_slot<R>(nix: &Nix, job: impl FnOnce() -> R) -> Result<R, ExecError> {
    let _slot = eval_slot(nix)
        .filter(|_| !nix.is_cancelled())
        .ok_or(ExecError::Cancelled(None))?;

    Ok(job())
}

#[must_use = "the job count is only computed"]
fn jobs_for(threads: usize, available_kib: Option<u64>, unmeasured: usize) -> usize {
    let by_memory = available_kib.map_or(unmeasured, |kib| {
        usize::try_from(kib / 2 / EVAL_MEMORY_KIB).unwrap_or(usize::MAX)
    });

    threads.min(by_memory).clamp(1, MAX_EVAL_JOBS)
}

fn mem_available_kib() -> Option<u64> {
    std::fs::read_to_string("/proc/meminfo")
        .ok()?
        .lines()
        .find_map(|line| line.strip_prefix("MemAvailable:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

fn configured_jobs(value: &str) -> Option<usize> {
    value.trim().parse::<usize>().ok().filter(|jobs| *jobs > 0)
}

#[must_use = "the job count is only computed"]
fn limit_for(configured: Option<usize>, budgeted: usize) -> usize {
    configured.map_or(budgeted, |jobs| {
        jobs.min(MAX_CONFIGURED_EVAL_JOBS).min(budgeted.max(1))
    })
}

#[must_use = "the job count is only computed"]
fn planned_jobs(configured: Option<usize>, threads: usize, available_kib: Option<u64>) -> usize {
    let unmeasured = configured.unwrap_or(UNMEASURED_EVAL_JOBS);

    limit_for(configured, jobs_for(threads, available_kib, unmeasured))
}

#[must_use = "the job count is only computed"]
pub fn eval_jobs() -> usize {
    let threads = std::thread::available_parallelism().map_or(1, core::num::NonZeroUsize::get);

    planned_jobs(*CONFIGURED_JOBS, threads, mem_available_kib())
}

fn eval_limit() -> usize {
    let limit = eval_jobs();

    if LOGGED_LIMIT.swap(limit, Ordering::Relaxed) != limit {
        log::debug!("{limit} concurrent evaluations");

        if let Some(jobs) = CONFIGURED_JOBS.filter(|jobs| limit < *jobs) {
            log::warn!("clamping DRAKEFLAKE_EVAL_JOBS={jobs} to {limit} for available memory");
        }
    }

    limit
}

pub fn eval_slot(nix: &Nix) -> Option<EvalSlot> {
    let limit = eval_limit();
    let priority = nix.priority();
    let urgent = priority.is_urgent();
    let pending = priority.take_pending();
    let _waiter = urgent.then(|| pending.unwrap_or_else(UrgentWaiter::register));
    let (used, freed) = &EVAL_SLOTS;
    let mut used = lock(used);

    while *used >= limit
        || (!urgent && URGENT_WAITING.load(Ordering::Relaxed) > 0 && *used + 1 >= limit)
    {
        if nix.is_cancelled() {
            return None;
        }

        used = freed
            .wait_timeout(used, POLL_INTERVAL)
            .map_or_else(|poisoned| poisoned.into_inner().0, |(guard, _)| guard);
    }

    *used += 1;
    drop(used);
    Some(EvalSlot)
}

/// Locks also after a panic of another holder, the guarded data stays usable.
pub fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests;
