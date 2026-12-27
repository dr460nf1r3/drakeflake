//! Garbage collection on the nodes, and restarts in groups that wait for each group to be healthy.

mod restart;

use core::time::Duration;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_exec::LineSink;
use drakeflake_fleet::{Colmena, GuardAnswer, GuardRequest, NodeName, Reach, UpkeepStep, freed};

use super::FleetMsg;
use super::check::NodeCheck;
use super::deploy::{Report, reporter};
use super::status::write_ssh_config;
use crate::hub::busy::Busy;
use crate::hub::operations::{Exclusive, Operation, Outcome};
use crate::hub::{Hub, HubError};

/// Firmware checks of a server can take minutes before its kernel starts.
const BOOT_LIMIT: Duration = Duration::from_mins(10);
const RETRY_EVERY: Duration = Duration::from_secs(5);

pub type ChoreStates = BTreeMap<String, ChoreState>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chore {
    /// Generations of the last days stay.
    Collect {
        keep_days: u16,
    },
    Restart {
        at_once: usize,
    },
}

#[derive(Debug, Clone)]
pub struct UpkeepRequest {
    pub nodes: Vec<NodeName>,
    pub chore: Chore,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChoreState {
    Waiting,
    Running,
    /// Restarted and not healthy yet.
    ComingBack,
    /// Holds the space a garbage collection freed.
    Done(Option<String>),
    Failed(String),
    /// An earlier group failed or the run was cancelled.
    NotStarted,
    /// Cancelled while it ran, so what the node does is not known.
    Stopped,
}

/// How long a restart may take and how often the nodes are asked.
#[derive(Debug, Clone, Copy)]
struct Patience {
    boot: Duration,
    retry: Duration,
}

pub(super) struct Upkeep<'a> {
    run: &'a Exclusive,
    colmena: &'a Colmena,
    dir: &'a Path,
    report: &'a Report,
    ssh_config: Option<PathBuf>,
    patience: Patience,
    states: ChoreStates,
}

impl Exclusive {
    fn upkeep(&self, dir: &Path, request: &UpkeepRequest, report: &Report) -> Outcome {
        let outcome = match self.deploy_colmena(dir) {
            Ok(colmena) => Upkeep::new(self, &colmena, dir, report).run(request),
            Err(problem) => {
                self.console()
                    .error(format!("Fleet: no maintenance ran. {problem}"));
                self.stopped_early()
            }
        };

        report(FleetMsg::UpkeepEnded(outcome));
        outcome
    }
}

impl<'a> Upkeep<'a> {
    pub(super) fn new(
        run: &'a Exclusive,
        colmena: &'a Colmena,
        dir: &'a Path,
        report: &'a Report,
    ) -> Self {
        Self {
            run,
            colmena,
            dir,
            report,
            ssh_config: write_ssh_config(&run.session().fleet_settings()),
            patience: Patience {
                boot: BOOT_LIMIT,
                retry: RETRY_EVERY,
            },
            states: ChoreStates::new(),
        }
    }

    /// Waits until a new system answers, which had no boot before.
    pub(super) fn wait_for_first_boot(&self, node: &NodeName) {
        let names = vec![node.as_str().to_owned()];
        (self.report)(FleetMsg::Checking(names));
        self.run.console().log(format!(
            "Fleet: waiting for {} to start its new system. Cancel ends only the wait.",
            node.as_str()
        ));

        _ = self.back_in_time(vec![node.clone()], &BTreeMap::new());
    }

    fn run(mut self, request: &UpkeepRequest) -> Outcome {
        self.set(&request.nodes, &ChoreState::Waiting);

        match request.chore {
            Chore::Collect { keep_days } => self.collect(&request.nodes, keep_days),
            Chore::Restart { at_once } => {
                for group in request.nodes.chunks(at_once.max(1)) {
                    if self.failed() || self.run.is_cancelled() {
                        self.set(group, &ChoreState::NotStarted);
                    } else {
                        self.restart(group);
                    }
                }
            }
        }

        let outcome = if self.run.is_cancelled() {
            self.stop_running();
            Outcome::Cancelled
        } else if self.failed() {
            Outcome::Failed
        } else {
            Outcome::Succeeded
        };

        self.tell_failed();
        outcome
    }

    fn collect(&mut self, nodes: &[NodeName], keep_days: u16) {
        self.set(nodes, &ChoreState::Running);
        self.run.console().log(format!(
            "Fleet: collecting garbage on {}. Generations of the last {keep_days} days stay.",
            joined(nodes)
        ));

        let output = {
            let hub = Arc::clone(self.run.hub());
            LineSink::new(move |line| hub.console().output(line))
        };

        let answers = self.ask(nodes, UpkeepStep::Collect { keep_days }, Some(&output));

        if self.run.is_cancelled() {
            return;
        }

        for (name, answer) in answers {
            let state = match answer {
                GuardAnswer::Done(lines) => ChoreState::Done(freed(&lines).map(str::to_owned)),
                GuardAnswer::Refused(why) => failed(why),
            };

            self.states.insert(name, state);
        }

        self.tell();
        self.check(nodes);
    }

    /// Reads the nodes again, so their rows show what the chore changed.
    fn check(&self, nodes: &[NodeName]) -> BTreeMap<String, Reach> {
        let names: Vec<String> = nodes.iter().map(|name| name.as_str().to_owned()).collect();
        let check = NodeCheck {
            colmena: self.colmena,
            dir: self.dir,
            nix: self.run.nix(),
            when: "of the maintenance",
        };

        self.run
            .check_nodes(&check, &names, self.report)
            .unwrap_or_default()
    }

    fn ask(
        &self,
        nodes: &[NodeName],
        step: UpkeepStep,
        output: Option<&LineSink>,
    ) -> BTreeMap<String, GuardAnswer> {
        let request = GuardRequest {
            flake_dir: self.dir,
            nodes,
            ssh_config: self.ssh_config.as_deref(),
        };

        self.colmena
            .upkeep(self.run.nix().context(), &request, step, output)
    }

    fn failed(&self) -> bool {
        self.states
            .values()
            .any(|state| matches!(state, ChoreState::Failed(_)))
    }

    fn stop_running(&mut self) {
        for state in self.states.values_mut() {
            if matches!(state, ChoreState::Running | ChoreState::ComingBack) {
                *state = ChoreState::Stopped;
            }
        }

        self.tell();
    }

    fn tell_failed(&self) {
        for (name, state) in &self.states {
            if let ChoreState::Failed(why) = state {
                self.run.console().error(format!("Fleet: {name}: {why}"));
            }
        }
    }

    fn set(&mut self, nodes: &[NodeName], state: &ChoreState) {
        for name in nodes {
            self.states.insert(name.as_str().to_owned(), state.clone());
        }

        self.tell();
    }

    fn tell(&self) {
        (self.report)(FleetMsg::Upkeep(self.states.clone()));
    }
}

fn failed(why: Option<String>) -> ChoreState {
    ChoreState::Failed(why.unwrap_or_else(|| "The node did not answer.".to_owned()))
}

fn joined(nodes: &[NodeName]) -> String {
    nodes
        .iter()
        .map(NodeName::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Runs one chore as the one exclusive operation.
pub fn upkeep(owner: &Arc<Hub>, request: UpkeepRequest) -> Result<(), HubError> {
    let target = owner.target().ok_or(HubError::NoTarget)?;
    let dir = target.local_dir().ok_or(HubError::NoLocalFlake)?;
    let report = reporter(owner, owner.session().generation());

    log::info!(
        "fleet maintenance on {} nodes: {:?}",
        request.nodes.len(),
        request.chore
    );

    owner.spawn_exclusive(Operation::FleetUpkeep, move |run| {
        let _busy = Busy::with_fleet();
        run.upkeep(&dir, &request, &report)
    })
}

#[cfg(test)]
mod tests;
