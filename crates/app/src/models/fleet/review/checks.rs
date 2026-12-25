use drakeflake_fleet::{Finding, UnitChanges, UnitName};
use serde_json::{Value, json};

use crate::hub::fleet::{NodeChecks, UnitCheck};

pub fn checks_json(checks: Option<&NodeChecks>) -> Value {
    let Some(checks) = checks else {
        return json!({ "findings": [], "units": { "state": "not_asked" } });
    };

    json!({
        "findings": checks.findings.iter().map(finding_json).collect::<Vec<_>>(),
        "units": units_json(&checks.units),
    })
}

pub fn finding_json(finding: &Finding) -> Value {
    let space =
        |kind: &str, need: u64, free: u64| json!({ "kind": kind, "need": need, "free": free });

    match finding {
        Finding::StoreFull(found) => space("store_full", found.need, found.free),
        Finding::StoreTight(found) => space("store_tight", found.need, found.free),
        Finding::BootFull(found) => space("boot_full", found.need, found.free),
        Finding::Reboot => json!({ "kind": "reboot" }),
        Finding::MissingSource { container, path } => {
            json!({ "kind": "missing_source", "container": container, "path": path })
        }
    }
}

fn units_json(units: &UnitCheck) -> Value {
    match units {
        UnitCheck::NotAsked => json!({ "state": "not_asked" }),
        UnitCheck::OtherFailed => json!({ "state": "other_failed" }),
        UnitCheck::NoRoom => json!({ "state": "no_room" }),
        UnitCheck::Failed(why) => {
            json!({ "state": "failed", "detail": why.as_deref().unwrap_or_default() })
        }
        UnitCheck::Changes(changes) => changes_json(changes),
    }
}

pub fn changes_json(changes: &UnitChanges) -> Value {
    json!({
        "state": "changes",
        "stop": names(&changes.stop),
        "restart": names(&changes.restart),
        "reload": names(&changes.reload),
        "start": names(&changes.start),
        "kept": names(&changes.kept),
        "containers": changes.containers().collect::<Vec<_>>(),
        "connection": names(changes.connection()),
    })
}

fn names<'a>(units: impl IntoIterator<Item = &'a UnitName>) -> Vec<&'a str> {
    units.into_iter().map(UnitName::as_str).collect()
}
