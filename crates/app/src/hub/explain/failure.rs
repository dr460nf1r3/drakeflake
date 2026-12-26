use core::cell::Cell;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use drakeflake_exec::LineSink;
use drakeflake_explain::{Cause, clean_line, explain};

use crate::hub::job::Job;
use crate::hub::operations::Exclusive;
use crate::hub::{Hub, Mode, Operation, lock};

/// Lines kept of a program. The errors come last, and a build before them can print millions.
const KEPT_LINES: usize = 400;

/// Bytes kept of one line.
const KEPT_BYTES: usize = 2000;

/// Why the operation failed so far, collected while it runs.
pub struct Failure {
    runs_nix: bool,
    /// Knows whether another target loaded since the operation began.
    pub(super) job: Job,
    pub(super) cause: Cell<Option<Cause>>,
    pub(super) mode: Cell<Option<Mode>>,
}

/// The end of what one program prints.
#[derive(Default)]
pub struct Tail(Option<Arc<Mutex<VecDeque<String>>>>);

impl Failure {
    pub fn new(hub: &Arc<Hub>, operation: Operation) -> Self {
        Self {
            runs_nix: operation.runs_nix(),
            job: Job::told_of_target(hub),
            cause: Cell::default(),
            mode: Cell::default(),
        }
    }
}

impl Tail {
    pub fn tap(&self, other: Option<LineSink>) -> Option<LineSink> {
        let Some(lines) = &self.0 else { return other };
        let lines = Arc::clone(lines);

        Some(LineSink::new(move |line| {
            if let Some(other) = &other {
                other.send(line);
            }

            keep(&mut lock(&lines), line);
        }))
    }

    fn text(&self) -> String {
        self.0.as_ref().map_or_else(String::new, |lines| {
            lock(lines).make_contiguous().join("\n")
        })
    }
}

impl Exclusive {
    pub(in crate::hub) fn tail(&self) -> Tail {
        Tail(self.failure().runs_nix.then(Arc::default))
    }

    pub(in crate::hub) fn note_failed_program(&self, tail: &Tail) {
        self.note_failed_nix(&tail.text());
    }

    /// The last program that failed ended the operation, so it takes the place of one before.
    pub(in crate::hub) fn note_failed_nix(&self, output: &str) {
        if let Some(cause) = explain(output) {
            self.failure().cause.set(Some(cause));
        }
    }

    pub(in crate::hub) fn note_mode(&self, mode: Mode) {
        self.failure().mode.set(Some(mode));
    }
}

fn keep(lines: &mut VecDeque<String>, line: &str) {
    if lines.len() == KEPT_LINES {
        lines.pop_front();
    }

    let mut line = clean_line(line);
    line.truncate(line.floor_char_boundary(KEPT_BYTES));
    lines.push_back(line);
}
