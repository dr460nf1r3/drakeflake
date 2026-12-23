use core::sync::atomic::{AtomicUsize, Ordering};
use std::ffi::OsStr;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use drakeflake_exec::{ExecError, LONG_TIMEOUT};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::command::{failure, json_arg, parse_json, run_nix_raw};
use crate::error::FlakeError;
use crate::nix::Nix;
use crate::parallel::par_map;
use crate::pool::{eval_jobs, eval_slot, lock};
use crate::tree::flatten_options;

/// Marks a skip list entry that `options-doc.nix` keeps without the part that fails.
pub const REDUCED_MARKER: char = '~';
const MAX_RETRIES: usize = 80;

const FRAME_MARKERS: [&str; 2] = [
    "while evaluating attribute '",
    "while evaluating the attribute '",
];

pub type OnSkip<'a> = &'a (dyn Fn(&str, usize) + Sync);

/// The entries left out because they fail to evaluate, and who hears of each new one with the count so far.
pub struct Skips<'a> {
    pub list: Vec<String>,
    pub on_skip: OnSkip<'a>,
}

impl<'a> Skips<'a> {
    #[must_use = "only builds the skip list"]
    pub const fn new(list: Vec<String>, on_skip: OnSkip<'a>) -> Self {
        Self { list, on_skip }
    }

    #[must_use = "only builds the skip list"]
    pub fn quiet(list: Vec<String>) -> Self {
        Self {
            list,
            on_skip: &ignore_skip,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Shard {
    pub index: usize,
    pub count: usize,
}

impl Shard {
    #[must_use = "the shard is only built"]
    pub const fn single() -> Self {
        Self { index: 0, count: 1 }
    }
}

impl core::fmt::Display for Shard {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}/{}", self.index, self.count)
    }
}

/// What a retry skips: `Degrade` first tries the entry without its value (`~name`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Broken {
    Degrade,
    Skip,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Output {
    Walker,
    Flat,
}

#[derive(Debug, Clone, Copy)]
pub struct EvalJob<'a> {
    pub what: &'a str,
    pub installable: &'a str,
    pub cwd: Option<&'a Path>,
    pub template: &'a str,
    pub broken: Broken,
    pub output: Output,
    pub split: usize,
    /// Takes the place of the lock of the flake. Nothing is written.
    pub lock: Option<&'a Path>,
}

fn lock_args(lock: Option<&Path>) -> impl Iterator<Item = &OsStr> {
    lock.into_iter().flat_map(|file| {
        [
            OsStr::new("--no-write-lock-file"),
            OsStr::new("--reference-lock-file"),
            file.as_os_str(),
        ]
    })
}

const fn ignore_skip(_: &str, _: usize) {}

/// Walker output nests keys that extend each other, so the deepest frame of the chain is the broken entry.
#[must_use = "stderr is only parsed"]
fn failing_attribute(stderr: &str) -> Option<String> {
    let mut frames = stderr.lines().flat_map(|line| {
        FRAME_MARKERS.iter().filter_map(move |marker| {
            let (_, rest) = line.split_once(marker)?;
            let (name, _) = rest.rsplit_once('\'')?;
            Some(unquote_attr(name))
        })
    });

    let outermost = frames.next()?;

    Some(frames.fold(outermost, |deepest, frame| {
        let extends = frame
            .strip_prefix(deepest.as_str())
            .is_some_and(|rest| rest.starts_with('.'));

        if extends { frame } else { deepest }
    }))
}

fn unquote_attr(text: &str) -> String {
    text.strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .map_or_else(
            || text.to_owned(),
            |inner| inner.replace("\\\"", "\"").replace("\\\\", "\\"),
        )
}

fn next_skip(skip: &[String], name: &str, broken: Broken) -> Option<String> {
    let bare = format!("{REDUCED_MARKER}{name}");

    if broken == Broken::Degrade && !skip.contains(&bare) {
        Some(bare)
    } else if !skip.iter().any(|entry| entry == name) {
        Some(name.to_owned())
    } else {
        None
    }
}

pub fn eval_with_retries(
    nix: &Nix,
    job: EvalJob<'_>,
    shard: &Shard,
    skip: &mut Vec<String>,
    on_skip: &dyn Fn(&str),
) -> Result<String, FlakeError> {
    let template = job.template;
    let shard_arg = json_arg(shard)?;

    for round in 1..=MAX_RETRIES {
        if nix.is_cancelled() {
            return Err(ExecError::Cancelled(None).into());
        }

        let Some(_slot) = eval_slot(nix).filter(|_| !nix.is_cancelled()) else {
            return Err(ExecError::Cancelled(None).into());
        };

        let apply = format!("({template}) {shard_arg} {}", json_arg(skip)?);
        let captured = run_nix_raw(
            nix,
            job.cwd,
            [
                "eval",
                "--json",
                "--show-trace",
                job.installable,
                "--apply",
                &apply,
            ]
            .into_iter()
            .map(OsStr::new)
            .chain(lock_args(job.lock)),
            LONG_TIMEOUT,
            log::Level::Debug,
        )?;

        if captured.success() {
            return Ok(captured.into_stdout());
        }

        let Some(entry) =
            failing_attribute(captured.stderr()).and_then(|bad| next_skip(skip, &bad, job.broken))
        else {
            let error = failure(captured.stderr());
            log::debug!("shard {shard}: evaluation failed and names nothing to skip: {error}");
            return Err(error);
        };

        log::debug!("shard {shard}: skipping {entry}, which fails to evaluate (round {round})");
        on_skip(&entry);
        skip.push(entry);
    }

    log::warn!(
        "shard {shard}: gave up after {MAX_RETRIES} retries ({} entries skipped)",
        skip.len()
    );
    Err(FlakeError::GaveUp {
        skipped: skip.len(),
    })
}

fn eval_sharded(
    nix: &Nix,
    job: EvalJob<'_>,
    skips: &mut Skips<'_>,
) -> Result<Vec<String>, FlakeError> {
    let on_skip = skips.on_skip;
    let count = eval_jobs() * job.split.max(1);

    // Relaxed: the count only numbers the progress messages.
    let total = AtomicUsize::new(skips.list.len());
    let shared = Mutex::new(core::mem::take(&mut skips.list));
    let workers = nix.child().workers(count);

    let run_shard = |index: usize, worker: &Nix| {
        let mut local = lock(&shared).clone();
        let selection = Shard { index, count };
        let result = eval_with_retries(worker, job, &selection, &mut local, &|entry| {
            on_skip(entry, total.fetch_add(1, Ordering::Relaxed) + 1);
        });

        let mut merged = lock(&shared);
        for entry in local {
            if !merged.contains(&entry) {
                merged.push(entry);
            }
        }

        result
    };

    let results = run_shards(workers, &run_shard);

    skips.list = shared.into_inner().unwrap_or_else(PoisonError::into_inner);
    first_failure(results)
}

/// The first real failure cancels the siblings, which would otherwise run to their long timeout.
fn run_shards(
    workers: Vec<Nix>,
    work: &(dyn Fn(usize, &Nix) -> Result<String, FlakeError> + Sync),
) -> Vec<Result<String, FlakeError>> {
    let threads = workers.len();

    par_map(workers, threads, |index, worker| {
        let result = work(index, &worker);

        if result.as_ref().is_err_and(|error| !error.is_cancelled()) {
            worker.cancel();
        }

        result
    })
}

/// A sibling stopped by the first real error reports `Cancelled`, which must not hide the cause.
fn first_failure(results: Vec<Result<String, FlakeError>>) -> Result<Vec<String>, FlakeError> {
    let mut outputs = Vec::with_capacity(results.len());
    let mut cancelled = None;

    for result in results {
        match result {
            Ok(output) => outputs.push(output),
            Err(error) if error.is_cancelled() => {
                cancelled.get_or_insert(error);
            }
            Err(error) => return Err(error),
        }
    }

    cancelled.map_or(Ok(outputs), Err)
}

pub fn eval_merged(
    nix: &Nix,
    job: EvalJob<'_>,
    skips: &mut Skips<'_>,
) -> Result<Map<String, Value>, FlakeError> {
    let started = Instant::now();
    let skipped_before = skips.list.len();
    let outputs = eval_sharded(nix, job, skips)?;
    let skip = &skips.list;
    let merged = merge_shards(&outputs, job.output)?;

    log::info!(
        "evaluated {} {} in {:.1}s ({} shards, {} newly skipped, {} skipped in total)",
        merged.len(),
        job.what,
        started.elapsed().as_secs_f32(),
        outputs.len(),
        skip.len().saturating_sub(skipped_before),
        skip.len()
    );
    if !skip.is_empty() && log::log_enabled!(log::Level::Debug) {
        log::debug!("{} skipped: {}", job.what, skip.join(", "));
    }

    Ok(merged)
}

pub fn merge_shards(outputs: &[String], shape: Output) -> Result<Map<String, Value>, FlakeError> {
    let mut merged = Map::new();

    for output in outputs {
        let value: Value = parse_json(output, "evaluation")?;

        if shape == Output::Walker {
            merged.extend(flatten_options(value));
        } else if let Value::Object(map) = value {
            merged.extend(map);
        } else {
            log::warn!("ignoring evaluation output that is not an object");
        }
    }

    Ok(merged)
}

#[cfg(test)]
mod tests;
