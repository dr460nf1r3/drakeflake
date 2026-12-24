//! QML orders the rows by these keys, so a refresh keeps the order the user picked. A null key
//! means the value is not known, and such rows go last in both directions.

use serde_json::{Map, Value, json};

/// The columns that can be sorted. The words match the column ids of the QML table.
const COLUMNS: [&str; 16] = [
    "node",
    "target",
    "tags",
    "online",
    "state",
    "failed",
    "sync",
    "test_live",
    "reboot",
    "commit",
    "kernel",
    "deployed",
    "uptime",
    "nixpkgs",
    "disk",
    "checked",
];

/// A row's state, from fine to broken. Each step is worse than every step before it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Severity {
    Running,
    Starting,
    OtherState,
    Degraded,
    Unreachable,
    DeployProblem,
    Broken,
}

impl Severity {
    const fn rank(self) -> u8 {
        match self {
            Self::Running => 0,
            Self::Starting => 1,
            Self::OtherState => 2,
            Self::Degraded => 3,
            Self::Unreachable => 4,
            Self::DeployProblem => 5,
            Self::Broken => 6,
        }
    }
}

pub(super) fn sort_keys(row: &Value) -> Value {
    let keys: Map<String, Value> = COLUMNS
        .iter()
        .map(|column| ((*column).to_owned(), key(row, column)))
        .collect();

    Value::Object(keys)
}

fn key(row: &Value, column: &str) -> Value {
    let online = row["reach"] == "online";

    match column {
        "node" => text(&row["name"]),
        "target" => text(&row["target"]),
        "tags" => {
            let tags: Vec<&str> = row["tags"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();

            text(&json!(tags.join(",")))
        }
        "online" => rank(&row["reach"], &["online", "offline", "failed"]),
        "state" => severity(row).map_or(Value::Null, |found| json!(found.rank())),
        "failed" if online => json!(row["failed_units"].as_array().map_or(0, Vec::len)),
        "sync" => rank(&row["in_sync"], &["yes", "same", "no", "not_evaluated"]),
        "test_live" if online => rank(&row["test_live"], &["no", "yes"]),
        "reboot" if online => rank(&row["reboot"], &["no", "needed"]),
        "commit" if online => rank(
            &row["commit"],
            &["matches", "dirty", "differs", "not_recorded"],
        ),
        "kernel" if online => text(&row["kernel"]),
        "deployed" if online => positive(&row["deployed"]),
        "uptime" if online => known(&row["uptime"]),
        "nixpkgs" if online => rank(&row["nixpkgs"], &["matches", "differs"]),
        "disk" if online => free_space(row),
        "checked" => positive(&row["checked_at"]),
        _ => Value::Null,
    }
}

fn severity(row: &Value) -> Option<Severity> {
    if row["broken"] == true {
        return Some(Severity::Broken);
    }

    let deploy_problem = matches!(
        row["deploy"].as_str(),
        Some("failed" | "stopped" | "not_started")
    ) || row["health"] == "unhealthy";

    if deploy_problem {
        return Some(Severity::DeployProblem);
    }

    match (row["reach"].as_str(), row["state"].as_str()) {
        (Some("offline" | "failed"), _) => Some(Severity::Unreachable),
        (Some("online"), Some("degraded")) => Some(Severity::Degraded),
        (Some("online"), Some("starting")) => Some(Severity::Starting),
        (Some("online"), Some("running")) => Some(Severity::Running),
        (Some("online"), Some(state)) if !state.is_empty() => Some(Severity::OtherState),
        _ => None,
    }
}

fn text(value: &Value) -> Value {
    match value.as_str() {
        Some(found) if !found.is_empty() => json!(found.to_lowercase()),
        Some(_) | None => Value::Null,
    }
}

fn rank(value: &Value, order: &[&str]) -> Value {
    value
        .as_str()
        .and_then(|word| order.iter().position(|each| *each == word))
        .map_or(Value::Null, |at| json!(at))
}

fn known(value: &Value) -> Value {
    value
        .as_i64()
        .filter(|number| *number >= 0)
        .map_or(Value::Null, |number| json!(number))
}

fn positive(value: &Value) -> Value {
    value
        .as_i64()
        .filter(|number| *number > 0)
        .map_or(Value::Null, |number| json!(number))
}

/// The smaller of the free bytes of `/` and `/nix`, so the fullest node sorts first.
fn free_space(row: &Value) -> Value {
    [&row["root_free"], &row["nix_free"]]
        .into_iter()
        .filter_map(|value| value.as_i64().filter(|bytes| *bytes >= 0))
        .min()
        .map_or(Value::Null, |bytes| json!(bytes))
}

#[cfg(test)]
mod tests;
