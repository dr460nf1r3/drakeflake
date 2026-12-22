use core::time::Duration;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};

use drakeflake_exec::{Context, ExecError, Invocation, LineSink};

use super::{Colmena, MAX_OUTPUT, failure};
use crate::checks::{NodeName, selector};
use crate::error::FleetError;
use crate::exec::{Exec, exec_args};
use crate::quote::remote_command;
use crate::status::{Escalation, NodeStatus, Reach, STATUS_SCRIPT, nodes_in, reach_of};

const LOCAL_OUTPUT: usize = 64 * 1024;

#[derive(Debug, Clone, Copy)]
pub struct StatusRequest<'a> {
    pub flake_dir: &'a Path,
    pub nodes: &'a [NodeName],
    /// Per node. ssh gets it as `ConnectTimeout`, and the whole run is killed after it plus the evaluation.
    pub timeout: Duration,
    pub ssh_config: Option<&'a Path>,
}

impl Colmena {
    /// One `colmena exec` over every requested node. A node that does not answer is offline, while
    /// a run that reaches no node at all is an evaluation error of the hive.
    pub fn status(
        &self,
        context: &Context,
        request: &StatusRequest<'_>,
    ) -> Result<BTreeMap<String, Reach>, FleetError> {
        if request.nodes.is_empty() {
            return Ok(BTreeMap::new());
        }

        let collected = Collected::default();
        let invocation = status_invocation(self, request).stderr_lines(collected.sink());

        match context.run(invocation) {
            Ok(captured) => reached(captured.stderr(), request.nodes)
                .or_else(|| captured.success().then(|| every_node_silent(request.nodes)))
                .ok_or_else(|| failure(&captured)),
            // One node that hangs keeps colmena running after the others answered.
            Err(error) if error.is_timeout() => {
                reached(&collected.text(), request.nodes).ok_or(FleetError::Run(error))
            }
            Err(error) => Err(FleetError::Run(error)),
        }
    }
}

/// The stderr of a run that may be killed. A node decides how much it prints, so it is bounded.
#[derive(Default)]
struct Collected(Arc<Mutex<String>>);

impl Collected {
    fn sink(&self) -> LineSink {
        let shared = Arc::clone(&self.0);

        LineSink::new(move |line| {
            let mut text = shared.lock().unwrap_or_else(PoisonError::into_inner);

            if text.len() + line.len() < MAX_OUTPUT {
                text.push_str(line);
                text.push('\n');
            }
        })
    }

    fn text(&self) -> String {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// `None` when colmena printed no line of any requested node.
fn reached(stderr: &str, nodes: &[NodeName]) -> Option<BTreeMap<String, Reach>> {
    let lines = nodes_in(stderr, nodes);

    (!lines.is_empty()).then(|| {
        nodes
            .iter()
            .map(|name| {
                let said = lines.get(name.as_str()).map_or(&[][..], Vec::as_slice);
                (name.as_str().to_owned(), reach_of(said))
            })
            .collect()
    })
}

fn every_node_silent(nodes: &[NodeName]) -> BTreeMap<String, Reach> {
    nodes
        .iter()
        .map(|name| (name.as_str().to_owned(), reach_of(&[])))
        .collect()
}

fn status_invocation<'a>(colmena: &Colmena, request: &StatusRequest<'a>) -> Invocation<'a> {
    let on = selector(request.nodes);
    let command = remote_command(["sh", "-c", STATUS_SCRIPT]);

    colmena.exec(
        &exec_args(&on, &command),
        &Exec {
            flake_dir: request.flake_dir,
            timeout: request.timeout,
            ssh_config: request.ssh_config,
            max_output: MAX_OUTPUT,
        },
    )
}

/// The same script for the node that is this machine, run here without colmena or ssh.
pub fn local_status(context: &Context, timeout: Duration) -> Result<Reach, ExecError> {
    let captured = context
        .run(Invocation::new("sh", ["-c", STATUS_SCRIPT], timeout).max_output(LOCAL_OUTPUT))?;

    Ok(NodeStatus::from_lines(captured.stdout().lines())
        .map_or(Reach::Failed(Escalation::NotInvolved, None), |status| {
            Reach::Online(Box::new(status))
        }))
}

#[cfg(test)]
mod tests;
