//! Rolls one node back to the system its record names, with `colmena exec` in the pty.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use drakeflake_exec::LineSink;
use drakeflake_fleet::{
    Colmena, NodeName, RollbackEnd, RollbackRecord, StorePath, rollback_args, rollback_end,
};

use super::FleetMsg;
use super::check::NodeCheck;
use super::deploy::{Report, reporter};
use super::records::{RecordFile, flake_key};
use crate::hub::argv::echo;
use crate::hub::busy::Busy;
use crate::hub::operations::{Exclusive, Outcome, Reporting};
use crate::hub::{Hub, HubError, lock};

/// Lines kept from the run, enough for the node's last lines and its `Failed:` line.
const MAX_LINES: usize = 2000;

/// The node and the system the sheet showed. The hub reads the record again and refuses when it changed.
#[derive(Debug, Clone)]
pub struct RollbackRequest {
    pub node: NodeName,
    pub target: StorePath,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RolledBack {
    Ended(RollbackEnd),
    Cancelled,
    /// Refused, or colmena could not be found or is too old. Holds why, as the Console does.
    NotRun(String),
}

struct RollBack {
    dir: PathBuf,
    node: NodeName,
    record: RollbackRecord,
    file: RecordFile,
}

impl Exclusive {
    fn roll_back_asked(&self, dir: &Path, request: &RollbackRequest, report: &Report) -> Outcome {
        match recorded(self.hub(), dir, request) {
            Ok(job) => {
                log::info!(
                    "rolling back fleet node {} to {} with goal {}",
                    job.node.as_str(),
                    job.record.target(),
                    job.record.goal.word()
                );

                self.roll_back(&job, report)
            }
            Err(refusal) => self.not_rolled_back(&request.node, &refusal, report),
        }
    }

    fn roll_back(&self, job: &RollBack, report: &Report) -> Outcome {
        match self.deploy_colmena(&job.dir) {
            Ok(colmena) => self.roll_back_with(&colmena, job, report),
            Err(problem) => self.not_rolled_back(&job.node, &problem.to_string(), report),
        }
    }

    fn not_rolled_back(&self, node: &NodeName, why: &str, report: &Report) -> Outcome {
        self.console()
            .error(format!("Fleet: cannot roll back. {why}"));

        let outcome = self.stopped_early();
        let result = match outcome {
            Outcome::Cancelled => RolledBack::Cancelled,
            Outcome::Failed | Outcome::Succeeded => RolledBack::NotRun(why.to_owned()),
        };

        report(rolled_back(node, result));
        outcome
    }

    fn roll_back_with(&self, colmena: &Colmena, job: &RollBack, report: &Report) -> Outcome {
        if self.is_cancelled() {
            return self.not_rolled_back(
                &job.node,
                "The roll back was cancelled before it started.",
                report,
            );
        }

        let args: Vec<OsString> = rollback_args(&job.node, &job.record)
            .into_iter()
            .map(OsString::from)
            .collect();

        let program = colmena.program().as_os_str();

        self.console().log(echo(program, &args));

        let lines = Arc::new(Mutex::new(VecDeque::new()));
        let tap = {
            let lines = Arc::clone(&lines);

            LineSink::new(move |line| keep_line(&mut lock(&lines), line))
        };

        let outcome = self.stream_pty_lines(program, &args, &job.dir, tap);

        let result = match outcome {
            Outcome::Cancelled => RolledBack::Cancelled,
            Outcome::Succeeded | Outcome::Failed => {
                let lines = lock(&lines);
                RolledBack::Ended(rollback_end(
                    job.node.as_str(),
                    lines.iter().map(String::as_str),
                    outcome == Outcome::Succeeded,
                ))
            }
        };

        if result == RolledBack::Ended(RollbackEnd::Succeeded) {
            self.clear_record(&job.file, &job.dir, &job.node, report);
        }

        let check = NodeCheck {
            colmena,
            dir: &job.dir,
            nix: &self.hub().nix_with(self.session().scoped_token()),
            when: "after the roll back",
        };

        _ = self.check_nodes(&check, &[job.node.as_str().to_owned()], report);
        report(rolled_back(&job.node, result));
        outcome
    }

    /// A roll back that worked has used its record, and an install removes the recorded system.
    /// The next deploy writes a new one.
    pub(super) fn clear_record(
        &self,
        file: &RecordFile,
        dir: &Path,
        node: &NodeName,
        report: &Report,
    ) {
        let flake = flake_key(dir);

        match file.update(&flake, |records| {
            records.remove(&flake, node.as_str());
        }) {
            Ok(left) => report(FleetMsg::Records(left)),
            Err(error) => self.console().warn(format!(
                "Fleet: the roll back record of {} stays. {error}",
                node.as_str()
            )),
        }
    }
}

/// The end of the run says how it went, so the oldest line goes first.
fn keep_line(lines: &mut VecDeque<String>, line: &str) {
    if lines.len() >= MAX_LINES {
        lines.pop_front();
    }

    lines.push_back(line.to_owned());
}

fn rolled_back(node: &NodeName, result: RolledBack) -> FleetMsg {
    FleetMsg::RolledBack {
        node: node.as_str().to_owned(),
        result,
    }
}

/// Starts the roll back as the one exclusive operation. It runs only for a node with a record
/// from a deploy this app made, and only for the system the user confirmed.
/// The records are read inside the operation, so a slow disk never blocks the page.
pub fn roll_back(owner: &Arc<Hub>, request: RollbackRequest) -> Result<(), HubError> {
    let target = owner.target().ok_or(HubError::NoTarget)?;
    let dir = target.local_dir().ok_or(HubError::NoLocalFlake)?;
    let report = reporter(owner, owner.session().generation());

    owner.spawn_exclusive("fleet-rollback", Reporting::Shown, move |run| {
        let _busy = Busy::with_fleet();
        run.roll_back_asked(&dir, &request, &report)
    })
}

/// The record of the node, or why it cannot go back to the system the sheet showed.
fn recorded(hub: &Hub, dir: &Path, request: &RollbackRequest) -> Result<RollBack, String> {
    let node = request.node.as_str();
    let file = RecordFile::for_hub(hub.caches())
        .ok_or("DrakeFlake has no state dir, so it has no roll back records.")?;

    let record = file
        .read()
        .map_err(|error| error.to_string())?
        .get(&flake_key(dir), node)
        .cloned()
        .ok_or_else(|| {
            format!(
                "There is no roll back record for {node}. DrakeFlake rolls back only a node that it deployed itself."
            )
        })?;

    if record.target() != &request.target {
        return Err(format!(
            "The roll back record of {node} changed. Open the roll back again to see the system it goes back to."
        ));
    }

    Ok(RollBack {
        dir: dir.to_path_buf(),
        node: request.node.clone(),
        record,
        file,
    })
}

#[cfg(test)]
mod tests;
