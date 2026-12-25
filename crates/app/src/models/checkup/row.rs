use drakeflake_checkup::{Finding, Fix, Kind};
use serde_json::{Value, json};

use super::useless::details;

pub fn row(id: usize, finding: &Finding, path: &str) -> Value {
    let (kind, other) = match &finding.kind {
        Kind::UnusedInput => ("unused", Value::Null),
        Kind::SecondCopy => ("copy", Value::Null),
        Kind::RepeatedPackage { file, line } => ("package", json!({ "file": file, "line": line })),
        Kind::DeadCode => ("dead", Value::Null),
        Kind::Lint => ("lint", Value::Null),
        Kind::Useless(found) => ("useless", details(found)),
    };

    let target = match &finding.fix {
        Some(Fix::Follow {
            target,
            parent: _,
            child: _,
        }) => target.as_str(),
        Some(
            Fix::RemoveInput(_)
            | Fix::DeadCode
            | Fix::Replace(_)
            | Fix::RemoveSetting {
                option: _,
                imported_by: _,
            },
        )
        | None => "",
    };

    json!({
        // QML would turn a number into a float.
        "id": id.to_string(),
        "kind": kind,
        "other": other,
        "file": finding.file,
        "path": path,
        "line": finding.site.line,
        "text": finding.text,
        "target": target,
        "fixable": finding.fix.is_some(),
    })
}
