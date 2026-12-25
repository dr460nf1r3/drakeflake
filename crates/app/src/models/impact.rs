use drakeflake_closure::Difference;
use drakeflake_impact::{FirewallChange, Impact};
use serde_json::{Value, json};

use super::fleet::{changes_json, finding_json};

/// Names come from the systems, so QML shows them as plain text.
pub fn impact_json(impact: &Impact) -> Value {
    json!({
        "same": impact.same,
        "findings": impact.findings.iter().map(finding_json).collect::<Vec<_>>(),
        "firewall": firewall_json(impact.firewall.as_ref()),
        "removed_users": impact.removed_users,
        "units": changes_json(&impact.units),
        "session": impact.session_units().collect::<Vec<_>>(),
        "packages": impact.packages.iter().map(package_json).collect::<Vec<_>>(),
        "old_size": impact.old_size,
        "new_size": impact.new_size,
    })
}

fn firewall_json(change: Option<&FirewallChange>) -> Value {
    let ports = |ports: &[drakeflake_impact::Port]| -> Vec<String> {
        ports.iter().map(ToString::to_string).collect()
    };

    match change {
        None => Value::Null,
        Some(FirewallChange::TurnedOn) => json!({ "state": "on" }),
        Some(FirewallChange::TurnedOff) => json!({ "state": "off" }),
        Some(FirewallChange::Ports { opened, closed }) => {
            json!({ "state": "ports", "opened": ports(opened), "closed": ports(closed) })
        }
    }
}

fn package_json(package: &Difference) -> Value {
    json!({
        "name": package.name,
        "old": package.old,
        "new": package.new,
        "old_size": package.old_size,
        "new_size": package.new_size,
    })
}

#[cfg(test)]
mod tests;
