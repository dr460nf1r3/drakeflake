//! The roll back record DrakeFlake writes before a deploy, and the `colmena exec` that goes back to it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::checks::{NodeName, StorePath};
use crate::deploy::Goal;
use crate::exec::{FAILED, UNREACHABLE, exec_args, node_lines};
use crate::quote::remote_command;
use crate::status::{NodeStatus, clean};

/// Sent through `sh -c` as one quoted word, with the system and the goal as its only arguments.
pub const ROLLBACK_SCRIPT: &str = include_str!("script/rollback.sh");
/// The script's exit code when the recorded system is no longer in the node's store.
const SYSTEM_GONE: &str = "Failed: Child process exited with error code: 3";
/// `$0` of the script, which `sh -c` needs before the arguments.
const SCRIPT_NAME: &str = "drakeflake";

/// The goals that change what a node runs, so only they get a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RollbackGoal {
    Switch,
    Boot,
    Test,
}

/// Whether the node was deployed again since, without a new record.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WrittenBy {
    #[default]
    LastDeploy,
    /// A later deploy could not read the node, so the roll back can skip a system.
    EarlierDeploy,
}

/// What one node ran before a deploy from DrakeFlake. Both paths passed the store path check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RollbackRecord {
    pub running: StorePath,
    pub boot_default: StorePath,
    pub goal: RollbackGoal,
    /// Seconds since the epoch.
    pub recorded_at: i64,
    #[serde(default)]
    pub written_by: WrittenBy,
}

/// The records of every flake, keyed by the flake's folder and the node name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RollbackRecords {
    flakes: BTreeMap<String, BTreeMap<String, RollbackRecord>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RollbackEnd {
    Succeeded,
    /// The recorded system was collected from the node's store.
    SystemGone,
    Unreachable,
    /// Holds the last line the node printed.
    Failed(Option<String>),
}

impl RollbackGoal {
    #[must_use = "only names the goal"]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Switch => "switch",
            Self::Boot => "boot",
            Self::Test => "test",
        }
    }
}

impl TryFrom<Goal> for RollbackGoal {
    type Error = Goal;

    fn try_from(goal: Goal) -> Result<Self, Self::Error> {
        match goal {
            Goal::Switch => Ok(Self::Switch),
            Goal::Boot => Ok(Self::Boot),
            Goal::Test => Ok(Self::Test),
            Goal::Build | Goal::Push | Goal::DryActivate | Goal::UploadKeys => Err(goal),
        }
    }
}

impl RollbackRecord {
    /// `None` when the status lacks the running system or the boot default.
    #[must_use = "the record is only built"]
    pub fn from_status(status: &NodeStatus, goal: RollbackGoal, now: i64) -> Option<Self> {
        Some(Self {
            running: status.current.clone()?,
            boot_default: status.profile.clone()?,
            goal,
            recorded_at: now,
            written_by: WrittenBy::LastDeploy,
        })
    }

    /// A boot deploy changed only the boot default, so that is what goes back.
    #[must_use = "only reads the record"]
    pub const fn target(&self) -> &StorePath {
        match self.goal {
            RollbackGoal::Boot => &self.boot_default,
            RollbackGoal::Switch | RollbackGoal::Test => &self.running,
        }
    }
}

impl RollbackRecords {
    /// Reads the file. A record that fails a check is dropped on its own, the others stay.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        let raw: BTreeMap<String, BTreeMap<String, Value>> = serde_json::from_str(text)?;

        let flakes = raw
            .into_iter()
            .map(|(flake, nodes)| {
                let nodes = nodes
                    .into_iter()
                    .filter(|(name, _)| name.parse::<NodeName>().is_ok())
                    .filter_map(|(name, record)| {
                        RollbackRecord::deserialize(record)
                            .inspect_err(|error| {
                                log::warn!("dropping the roll back record of {name}: {error}");
                            })
                            .ok()
                            .map(|record| (name, record))
                    })
                    .collect::<BTreeMap<_, _>>();

                (flake, nodes)
            })
            .filter(|(_, nodes)| !nodes.is_empty())
            .collect();

        Ok(Self { flakes })
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.flakes)
    }

    #[must_use = "only reads the records"]
    pub fn get(&self, flake: &str, node: &str) -> Option<&RollbackRecord> {
        self.flakes.get(flake)?.get(node)
    }

    #[must_use = "only reads the records"]
    pub fn of_flake(&self, flake: &str) -> BTreeMap<String, RollbackRecord> {
        self.flakes.get(flake).cloned().unwrap_or_default()
    }

    /// A new deploy replaces the node's record.
    pub fn insert(&mut self, flake: &str, node: &NodeName, record: RollbackRecord) {
        self.flakes
            .entry(flake.to_owned())
            .or_default()
            .insert(node.as_str().to_owned(), record);
    }

    /// `None` removes the record.
    pub fn set(&mut self, flake: &str, node: &str, record: Option<RollbackRecord>) {
        match record {
            Some(record) => {
                self.flakes
                    .entry(flake.to_owned())
                    .or_default()
                    .insert(node.to_owned(), record);
            }
            None => {
                self.remove(flake, node);
            }
        }
    }

    /// A deploy that could not read the node keeps its record, which is then from an earlier one.
    pub fn outlive_deploy(&mut self, flake: &str, node: &str) {
        if let Some(record) = self
            .flakes
            .get_mut(flake)
            .and_then(|nodes| nodes.get_mut(node))
        {
            record.written_by = WrittenBy::EarlierDeploy;
        }
    }

    pub fn remove(&mut self, flake: &str, node: &str) -> Option<RollbackRecord> {
        let nodes = self.flakes.get_mut(flake)?;
        let removed = nodes.remove(node);

        if nodes.is_empty() {
            self.flakes.remove(flake);
        }

        removed
    }
}

/// The arguments after the colmena program. The script is one quoted word, so the node's shell
/// passes the system and the goal to it unsplit.
#[must_use = "the argv is only built"]
pub fn rollback_args(node: &NodeName, record: &RollbackRecord) -> Vec<String> {
    let command = remote_command([
        "sh",
        "-c",
        ROLLBACK_SCRIPT,
        SCRIPT_NAME,
        record.target().as_str(),
        record.goal.word(),
    ]);

    exec_args(node.as_str(), &command)
}

/// What the run said about `node`. The exit code of colmena still decides success.
#[must_use = "only reads the output"]
pub fn rollback_end<'a>(
    node: &str,
    output: impl IntoIterator<Item = &'a str>,
    succeeded: bool,
) -> RollbackEnd {
    let lines: Vec<&str> = node_lines(node, output).map(str::trim).collect();

    if succeeded {
        return RollbackEnd::Succeeded;
    }

    match lines.iter().rev().find(|line| line.starts_with(FAILED)) {
        Some(&SYSTEM_GONE) => RollbackEnd::SystemGone,
        Some(&UNREACHABLE) => RollbackEnd::Unreachable,
        Some(_) | None => RollbackEnd::Failed(
            lines
                .iter()
                .rev()
                .find(|line| !line.is_empty() && !line.starts_with(FAILED))
                .and_then(|line| clean(line)),
        ),
    }
}

#[cfg(test)]
mod tests;
