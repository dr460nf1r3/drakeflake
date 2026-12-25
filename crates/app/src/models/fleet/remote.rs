#[cfg(test)]
mod tests;

use drakeflake_fleet::{Cut, Journal};
use serde_json::{Value, json};

use super::FleetModel;
use crate::hub::fleet;
use crate::hub::fleet::NodeLog;

/// The unit log the details of one row show. Only the last asked log is kept.
#[derive(Debug, Default)]
pub(super) enum ShownLog {
    #[default]
    Nothing,
    Reading {
        node: String,
        unit: String,
    },
    Read(Box<NodeLog>),
}

/// The ssh command the last **Open terminal** ran, or why it did not run.
#[derive(Debug, Default)]
pub(super) struct LastTerminal {
    node: String,
    command: String,
    error: String,
}

impl FleetModel {
    pub(super) fn start_log(&mut self, node: &str, unit: &str) -> String {
        match fleet::read_journal(&self.hub, node, unit) {
            Ok(()) => {
                self.log = ShownLog::Reading {
                    node: node.to_owned(),
                    unit: unit.to_owned(),
                };
                self.state_changed();
                String::new()
            }
            Err(error) => error.to_string(),
        }
    }

    /// A log read for a node or unit the details no longer ask for is dropped.
    pub(super) fn take_log(&mut self, read: Box<NodeLog>) {
        let asked = match &self.log {
            ShownLog::Reading { node, unit } => *node == read.node && *unit == read.unit,
            ShownLog::Nothing | ShownLog::Read(_) => false,
        };

        if asked {
            self.log = ShownLog::Read(read);
        }
    }

    pub(super) fn log_json(&self) -> Value {
        match &self.log {
            ShownLog::Nothing => json!({}),
            ShownLog::Reading { node, unit } => json!({
                "node": node,
                "unit": unit,
                "running": true,
                "text": "",
                "cut": false,
                "error": "",
                "message": "",
            }),
            ShownLog::Read(read) => {
                let (text, cut, error, message) = match &read.found {
                    Ok(Journal::Lines { text, cut }) => {
                        (text.as_str(), *cut == Cut::AtLimit, "", String::new())
                    }
                    Ok(Journal::NoAccess) => ("", false, "no_access", String::new()),
                    Ok(Journal::Unreachable) => ("", false, "unreachable", String::new()),
                    Ok(Journal::Failed(line)) => {
                        ("", false, "failed", line.clone().unwrap_or_default())
                    }
                    Err(problem) => ("", false, problem.kind(), problem.to_string()),
                };

                json!({
                    "node": read.node,
                    "unit": read.unit,
                    "running": false,
                    "text": text,
                    "cut": cut,
                    "error": error,
                    "message": message,
                })
            }
        }
    }

    pub(super) fn start_terminal(&mut self, name: &str) -> String {
        let Some(node) = self.nodes.iter().find(|node| node.name == name) else {
            return format!("No node \"{name}\" in the hive");
        };

        let (command, error) =
            match fleet::open_terminal(&self.hub, node, self.local_host.as_deref()) {
                Ok(script) => (script, String::new()),
                Err(error) => (String::new(), error.to_string()),
            };

        self.terminal = LastTerminal {
            node: name.to_owned(),
            command,
            error: error.clone(),
        };
        self.state_changed();
        error
    }

    pub(super) fn terminal_json(&self) -> Value {
        json!({
            "node": self.terminal.node,
            "command": self.terminal.command,
            "error": self.terminal.error,
        })
    }
}
