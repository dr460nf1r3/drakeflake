use drakeflake_closure::{ClosureError, Step, Timeline};
use serde_json::{Value, json};

use crate::hub::{Reply, Request, Ticket};

const SHOWN: usize = 100;

#[derive(Default)]
pub struct History {
    found: Option<Timeline>,
    request: Request,
}

impl History {
    pub fn start(&mut self, ticket: Ticket) {
        self.request.ask((), ticket);
    }

    pub fn reset(&mut self) {
        self.found = None;
        self.request.reset();
    }

    pub const fn is_loading(&self) -> bool {
        self.request.is_running()
    }

    pub fn arrived(&mut self, reply: Reply<Timeline, ClosureError>) {
        if let Some(timeline) = self.request.answer(reply) {
            self.found = Some(timeline);
        }
    }

    pub fn error(&self) -> String {
        self.request.error()
    }

    pub fn find(&self, query: &str) -> Value {
        let found = self
            .found
            .as_ref()
            .map_or_else(Vec::new, |timeline| timeline.find(query));

        json!({
            "matches": found.len(),
            "rows": found
                .iter()
                .take(SHOWN)
                .map(|(name, steps)| {
                    json!({
                        "name": name,
                        "now": steps.last().map_or_else(String::new, |step| joined(&step.after)),
                        "steps": steps.iter().rev().map(step).collect::<Value>(),
                    })
                })
                .collect::<Value>(),
        })
    }
}

fn step(step: &Step) -> Value {
    json!({
        "id": step.id,
        "date": step.date,
        "before": joined(&step.before),
        "after": joined(&step.after),
        "oldest": step.oldest,
    })
}

fn joined(versions: &std::collections::BTreeSet<String>) -> String {
    versions
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
pub mod tests;
