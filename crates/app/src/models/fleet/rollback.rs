use drakeflake_fleet::{
    Health, Node, NodeName, RollbackEnd, StorePath, Unhealthy, UnitName, WrittenBy,
};
use serde_json::{Map, Value, json};

use super::FleetModel;
use super::phase::Phase;
use crate::hub::fleet;
use crate::hub::fleet::{HealthReport, NodeRecords, RollbackRequest, RolledBack};

/// The roll back that runs, or the one that ran last. QML shows its node and how it ended.
#[derive(Debug, Default)]
pub struct LastRollback {
    node: String,
    running: bool,
    /// Empty while it runs.
    result: &'static str,
    detail: String,
}

impl LastRollback {
    pub(super) fn running_on(node: &str) -> Self {
        Self {
            node: node.to_owned(),
            running: true,
            ..Self::default()
        }
    }
}

impl FleetModel {
    pub(super) const fn rollback_running(&self) -> bool {
        self.rollback.running
    }

    pub(super) fn take_records(&mut self, records: NodeRecords) {
        self.records = records;
    }

    pub(super) fn take_health(&mut self, report: HealthReport) {
        self.health = report.nodes;
        self.unrecorded = report.unrecorded.into_iter().collect();
    }

    pub(super) fn take_rolled_back(&mut self, node: String, result: &RolledBack) {
        let (word, detail) = match result {
            RolledBack::Ended(RollbackEnd::Succeeded) => ("succeeded", None),
            RolledBack::Ended(RollbackEnd::SystemGone) => ("system_gone", None),
            RolledBack::Ended(RollbackEnd::Unreachable) => ("unreachable", None),
            RolledBack::Ended(RollbackEnd::Failed(line)) => ("failed", line.clone()),
            RolledBack::Cancelled => ("cancelled", None),
            RolledBack::NotRun(why) => ("not_run", Some(why.clone())),
        };

        // The node no longer runs what was deployed and what the health check judged.
        if word == "succeeded" {
            self.health.remove(&node);
            self.progress.remove(&node);
        }

        self.rollback = LastRollback {
            node,
            running: false,
            result: word,
            detail: detail.unwrap_or_default(),
        };
    }

    /// The record is dropped here too, since a load can have read the file before the install ended.
    pub(super) fn forget_old_system(&mut self, node: &str) {
        self.records.remove(node);
        self.health.remove(node);
        self.unrecorded.remove(node);
    }

    pub(super) fn rollback_json(&self) -> Value {
        json!({
            "node": self.rollback.node,
            "running": self.rollback.running,
            "result": self.rollback.result,
            "detail": self.rollback.detail,
        })
    }

    /// Returns why nothing started, or an empty text. `target` is the system the sheet showed.
    pub(super) fn start_roll_back(&mut self, name: &str, target: &str) -> String {
        if self.rollback.running || self.deploying {
            return "Another fleet operation is still running.".to_owned();
        }

        // Rows kept over a reload can name nodes the flake no longer has.
        if self.phase != Phase::Ready {
            return "The hive is being read. Roll back once the node list is ready.".to_owned();
        }

        let Some(node) = self.nodes.iter().find(|node| node.name == name) else {
            return format!("There is no node {name} in the hive.");
        };

        if !self.deployable(node) || !self.records.contains_key(name) {
            return format!(
                "{name} has no roll back record from a deploy of this app, so it cannot be rolled back from here."
            );
        }

        let (Ok(parsed), Ok(target)) = (name.parse::<NodeName>(), target.parse::<StorePath>())
        else {
            return format!("{name} cannot be rolled back to {target}.");
        };

        match fleet::roll_back(
            &self.hub,
            RollbackRequest {
                node: parsed,
                target,
            },
        ) {
            Ok(()) => {
                self.forget_results();
                self.rollback = LastRollback::running_on(name);
                self.state_changed();
                String::new()
            }
            Err(error) => error.to_string(),
        }
    }

    pub(super) fn rollback_columns(&self, node: &Node) -> Map<String, Value> {
        let health = self.health.get(&node.name);
        let record = self
            .records
            .get(&node.name)
            .filter(|_| self.deployable(node));

        let mut columns = Map::new();
        columns.insert(
            "health".into(),
            json!(match health {
                Some(Health::Healthy) => "healthy",
                Some(Health::Unhealthy(_) | Health::Pending(_)) => "unhealthy",
                None => "",
            }),
        );
        columns.insert(
            "health_reasons".into(),
            match health {
                Some(Health::Unhealthy(reasons)) => reasons.iter().map(reason_json).collect(),
                Some(Health::Pending(reason)) => json!([reason_json(reason)]),
                Some(Health::Healthy) | None => json!([]),
            },
        );
        columns.insert(
            "unrecorded".into(),
            json!(self.unrecorded.contains(&node.name)),
        );
        columns.insert(
            "rollback".into(),
            record.map_or(Value::Null, |record| {
                json!({
                    "target": record.target().as_str(),
                    "goal": record.goal.word(),
                    "recorded_at": record.recorded_at,
                    "earlier": record.written_by == WrittenBy::EarlierDeploy,
                })
            }),
        );
        columns
    }
}

fn reason_json(reason: &Unhealthy) -> Value {
    let detail = match reason {
        Unhealthy::Offline | Unhealthy::CheckFailed | Unhealthy::OtherSystem(None) => String::new(),
        Unhealthy::OtherSystem(Some(running)) => running.as_str().to_owned(),
        Unhealthy::StateWorse(state) => state.clone(),
        Unhealthy::NewFailedUnits(units) => units
            .iter()
            .map(UnitName::as_str)
            .collect::<Vec<_>>()
            .join(", "),
    };

    json!({ "reason": reason.word(), "detail": detail })
}

#[cfg(test)]
mod tests;
