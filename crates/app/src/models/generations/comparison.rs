use drakeflake_git::Revision;
use drakeflake_store::{Difference, DifferenceKind, DifferentPart};
use drakeflake_validate::display_value;
use serde_json::{Value, json};

use crate::hub::comparison::{Comparison, ComparisonError, Side};
use crate::hub::{Reply, Request, Ticket};
use crate::models::one_line;

const LINES_SHOWN: usize = 20;
const VALUE_LENGTH: usize = 300;

#[derive(Default)]
pub struct Compared {
    revisions: Vec<Revision>,
    /// The commits are read again whenever they can have changed. Until then the old ones stay.
    known: bool,
    request: Request,
    result: Option<Comparison>,
}

impl Compared {
    pub fn revisions_arrived(&mut self, found: Vec<Revision>) {
        self.revisions = found;
        self.known = true;
    }

    pub fn arrived(&mut self, reply: Reply<Comparison, ComparisonError>) {
        if let Some(comparison) = self.request.answer(reply) {
            self.result = Some(comparison);
        }
    }

    /// A save or an editor may have changed the flake since.
    pub fn revisions_asked(&mut self) {
        self.known = false;
        self.result = self
            .result
            .take()
            .filter(|found| found.from != Side::Now && found.to != Side::Now);
    }

    pub fn start(&mut self, ticket: Ticket) {
        self.request.ask((), ticket);
        self.result = None;
    }

    pub fn cancel(&mut self) {
        self.request.cancel();
    }

    pub fn reset(&mut self) {
        self.request.reset();
        self.revisions = Vec::new();
        self.known = false;
        self.result = None;
    }

    pub const fn is_running(&self) -> bool {
        self.request.is_running()
    }

    pub fn error(&self) -> String {
        self.request.error()
    }

    pub fn revisions(&self) -> Value {
        let commits: Vec<Value> = self
            .revisions
            .iter()
            .map(|commit| {
                json!({
                    "hash": commit.hash,
                    "date": commit.date,
                    "subject": commit.subject,
                })
            })
            .collect();

        json!({ "known": self.known, "commits": commits })
    }

    pub fn value(&self) -> Value {
        self.result.as_ref().map_or(Value::Null, |found| {
            json!({
                "from": found.from.as_str(),
                "to": found.to.as_str(),
                "rows": found.found.iter().map(row).collect::<Value>(),
                "unread": found.unread,
                "skipped": found.skipped,
            })
        })
    }
}

fn row(difference: &Difference) -> Value {
    let kind = match difference.kind {
        DifferenceKind::Set => "set",
        DifferenceKind::Unset => "unset",
        DifferenceKind::Changed => "changed",
    };

    json!({
        "name": difference.name.as_str(),
        "kind": kind,
        "lines": difference.lines.iter().take(LINES_SHOWN).map(line).collect::<Value>(),
        "more": difference.lines.len().saturating_sub(LINES_SHOWN),
    })
}

fn line(part: &DifferentPart) -> String {
    let shown = |value: &Value| one_line(&display_value(value), VALUE_LENGTH);

    let change = match (&part.before, &part.after) {
        (Some(before), Some(after)) => format!("{} → {}", shown(before), shown(after)),
        (Some(before), None) => format!("− {}", shown(before)),
        (None, Some(after)) => format!("+ {}", shown(after)),
        (None, None) => String::new(),
    };

    if part.at.is_empty() {
        change
    } else {
        format!("{}: {change}", part.at.join("."))
    }
}

#[cfg(test)]
pub mod tests;
