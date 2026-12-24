use drakeflake_closure::{ClosureError, Step, Timeline};
use serde_json::{Value, json};

const SHOWN: usize = 100;

#[derive(Default)]
pub struct History {
    found: Option<Timeline>,
    loading: bool,
    error: String,
}

impl History {
    pub const fn start(&mut self) {
        self.loading = true;
    }

    pub const fn is_loading(&self) -> bool {
        self.loading
    }

    pub fn arrived(&mut self, found: Result<Timeline, ClosureError>) {
        self.loading = false;
        self.error.clear();

        match found {
            Ok(timeline) => self.found = Some(timeline),
            Err(error) => self.error = error.to_string(),
        }
    }

    pub fn error(&self) -> String {
        self.error.clone()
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
