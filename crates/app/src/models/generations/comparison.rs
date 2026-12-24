use drakeflake_exec::CancelToken;
use drakeflake_flake::Target;
use drakeflake_store::{Difference, DifferenceKind, DifferentPart};
use drakeflake_validate::display_value;
use serde_json::{Value, json};

use crate::hub::comparison::{Comparison, ComparisonError, Side};
use crate::hub::revisions::Revision;
use crate::models::one_line;

const LINES_SHOWN: usize = 20;
const VALUE_LENGTH: usize = 300;

#[derive(Default)]
pub struct Compared {
    target: Option<Target>,
    revisions: Option<Vec<Revision>>,
    running: Option<CancelToken>,
    result: Option<Comparison>,
    error: String,
}

impl Compared {
    pub fn revisions_arrived(&mut self, target: Option<Target>, found: Vec<Revision>) {
        if target != self.target {
            self.result = None;
            self.error.clear();
        }

        self.target = target;
        self.revisions = Some(found);
    }

    pub fn arrived(&mut self, result: Result<Comparison, ComparisonError>) {
        self.running = None;

        match result {
            Ok(comparison) => self.result = Some(comparison),
            Err(error) if error.is_cancelled() => {}
            Err(error) => self.error = error.to_string(),
        }
    }

    /// A save or an editor may have changed the flake since.
    pub fn forget_now(&mut self) {
        self.result = self
            .result
            .take()
            .filter(|found| found.from != Side::Now && found.to != Side::Now);
    }

    pub fn start(&mut self, token: CancelToken) {
        self.running = Some(token);
        self.result = None;
        self.error.clear();
    }

    pub fn cancel(&self) {
        if let Some(token) = &self.running {
            token.cancel();
        }
    }

    pub const fn is_running(&self) -> bool {
        self.running.is_some()
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub fn revisions(&self) -> Value {
        let commits: Vec<Value> = self
            .revisions
            .iter()
            .flatten()
            .map(|commit| {
                json!({
                    "hash": commit.hash,
                    "date": commit.date,
                    "subject": commit.subject,
                })
            })
            .collect();

        json!({ "known": self.revisions.is_some(), "commits": commits })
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
mod tests;
