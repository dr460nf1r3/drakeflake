//! The status check before a deploy and the roll back record written from it.

use std::collections::{BTreeMap, BTreeSet};

use drakeflake_exec::unix_now;
use drakeflake_fleet::{Colmena, NodeName, NodeStatus, Reach, RollbackGoal, RollbackRecord};

use super::super::FleetMsg;
use super::super::check::{NodeCheck, Stopped};
use super::super::records::flake_key;
use super::{CANCELLED, Deploy, Report};
use crate::hub::operations::Exclusive;

/// What the nodes ran before the deploy. The health check compares with it.
#[derive(Debug, Default)]
pub struct Before {
    pub statuses: BTreeMap<String, NodeStatus>,
    /// Nodes whose state could not be read, so they have no roll back record.
    pub unrecorded: Vec<String>,
    /// The record each node had before this deploy wrote its own.
    pub replaced: BTreeMap<String, Option<RollbackRecord>>,
}

impl Exclusive {
    /// Writes the record of every node that answered before `colmena apply` starts. A record that
    /// cannot be written stops the deploy, since the user could not go back.
    pub(super) fn record_before(
        &self,
        colmena: &Colmena,
        deploy: &Deploy<'_>,
        recording: &[(NodeName, RollbackGoal)],
        report: &Report,
    ) -> Result<Before, String> {
        let check = NodeCheck {
            colmena,
            dir: deploy.dir,
            nix: self.nix(),
            when: "before the deploy",
        };

        let names: Vec<String> = recording
            .iter()
            .map(|(name, _)| name.as_str().to_owned())
            .collect();

        let reach = self
            .check_nodes(&check, &names, report)
            .map_err(|Stopped| CANCELLED.to_owned())?;

        let (mut before, records) = split(recording, &reach, unix_now());

        let Some(file) = deploy.records else {
            self.console()
                .warn("Fleet: no state dir, so this deploy has no roll back record.");
            before.unrecorded.extend(
                records
                    .into_iter()
                    .map(|(name, _)| name.as_str().to_owned()),
            );
            return Ok(before);
        };

        let flake = flake_key(deploy.dir);
        let recorded: Vec<String> = records
            .iter()
            .map(|(name, _)| name.as_str().to_owned())
            .collect();

        let after = file
            .update(&flake, |stored| {
                before.replaced = names
                    .iter()
                    .map(|name| (name.clone(), stored.get(&flake, name).cloned()))
                    .collect();

                for (name, record) in records {
                    stored.insert(&flake, &name, record);
                }

                for name in &before.unrecorded {
                    stored.outlive_deploy(&flake, name);
                }
            })
            .map_err(|error| {
                format!("the roll back record was not written, so nothing was deployed. {error}")
            })?;

        if !recorded.is_empty() {
            self.console().log(format!(
                "Fleet: recorded what {} ran, for a roll back.",
                recorded.join(", ")
            ));
        }

        if !before.unrecorded.is_empty() {
            self.console().warn(format!(
                "Fleet: no roll back record for {}. Their state could not be read before the deploy.",
                before.unrecorded.join(", ")
            ));
        }

        report(FleetMsg::Records(after));
        Ok(before)
    }

    /// A node that runs what it ran before can still go back to where the deploy before this one started.
    pub(super) fn put_records_back(
        &self,
        deploy: &Deploy<'_>,
        before: Before,
        untouched: &BTreeSet<String>,
        report: &Report,
    ) {
        let replaced: Vec<_> = before
            .replaced
            .into_iter()
            .filter(|(name, _)| untouched.contains(name))
            .collect();

        let Some(file) = deploy.records.filter(|_| !replaced.is_empty()) else {
            return;
        };

        let flake = flake_key(deploy.dir);
        let after = file.update(&flake, |stored| {
            for (name, record) in replaced {
                stored.set(&flake, &name, record);
            }
        });

        match after {
            Ok(after) => report(FleetMsg::Records(after)),
            Err(error) => self.console().warn(format!(
                "Fleet: the earlier roll back record was not put back. {error}"
            )),
        }
    }
}

/// The record of every node that answered, and the nodes that did not.
fn split(
    nodes: &[(NodeName, RollbackGoal)],
    reach: &BTreeMap<String, Reach>,
    at: i64,
) -> (Before, Vec<(NodeName, RollbackRecord)>) {
    let mut before = Before::default();
    let mut records = Vec::new();

    for (name, goal) in nodes {
        let read = match reach.get(name.as_str()) {
            Some(Reach::Online(found)) => Some(found.as_ref().clone()),
            Some(Reach::Offline(_) | Reach::Failed(..)) | None => None,
        };

        match read
            .as_ref()
            .and_then(|found| RollbackRecord::from_status(found, *goal, at))
        {
            Some(record) => records.push((name.clone(), record)),
            None => before.unrecorded.push(name.as_str().to_owned()),
        }

        if let Some(found) = read {
            before.statuses.insert(name.as_str().to_owned(), found);
        }
    }

    (before, records)
}
