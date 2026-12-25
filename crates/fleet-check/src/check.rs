use core::time::Duration;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use drakeflake_evaluate::FleetProblem;
use drakeflake_exec::Context;
use drakeflake_fleet::{Colmena, Escalation, Node, NodeName, Reach, StatusRequest, local_status};

/// A node to ask. Only nodes with a target host, or this machine, are checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckNode {
    pub name: String,
    pub place: Place,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Remote,
    /// The node is this machine, so the script runs here without colmena.
    ThisMachine,
}

pub struct Check<'a> {
    pub context: &'a Context,
    pub flake_dir: &'a Path,
    /// Per node.
    pub timeout: Duration,
    /// Asked only when a remote node is checked, as `ssh_config` is.
    pub colmena: &'a dyn Fn() -> Result<Colmena, FleetProblem>,
    pub ssh_config: &'a dyn Fn() -> Option<PathBuf>,
}

#[derive(Debug)]
pub struct Checked {
    pub reach: BTreeMap<String, Reach>,
    /// Not asked, since colmena would read the name as a selector.
    pub refused: Vec<String>,
    /// Why no remote node was asked. This machine is in `reach` all the same.
    pub problem: Option<FleetProblem>,
}

impl CheckNode {
    /// `None` for a node that does not evaluate or has nothing to check.
    #[must_use = "only looks at the node"]
    pub fn of(node: &Node, local_host: Option<&str>) -> Option<Self> {
        let place = if node.is_this_machine(local_host) {
            Place::ThisMachine
        } else if node.target().is_some() {
            Place::Remote
        } else {
            return None;
        };

        node.broken.is_none().then(|| Self {
            name: node.name.clone(),
            place,
        })
    }
}

impl Check<'_> {
    #[must_use = "the status is the only result"]
    pub fn run(&self, nodes: &[CheckNode]) -> Checked {
        let mut reach = BTreeMap::new();
        let mut names = Vec::new();
        let mut refused = Vec::new();

        for node in nodes {
            match node.place {
                Place::ThisMachine => {
                    reach.insert(node.name.clone(), self.this_machine());
                }
                Place::Remote => match node.name.parse() {
                    Ok(name) => names.push(name),
                    Err(_) => refused.push(node.name.clone()),
                },
            }
        }

        let problem = self.remote(&names).map(|found| reach.extend(found)).err();

        Checked {
            reach,
            refused,
            problem,
        }
    }

    fn this_machine(&self) -> Reach {
        local_status(self.context, self.timeout)
            .unwrap_or_else(|error| Reach::Failed(Escalation::NotInvolved, Some(error.to_string())))
    }

    fn remote(&self, names: &[NodeName]) -> Result<BTreeMap<String, Reach>, FleetProblem> {
        if names.is_empty() {
            return Ok(BTreeMap::new());
        }

        let colmena = (self.colmena)()?;
        let ssh_config = (self.ssh_config)();
        let request = StatusRequest {
            flake_dir: self.flake_dir,
            nodes: names,
            timeout: self.timeout,
            ssh_config: ssh_config.as_deref(),
        };

        log::info!("checking the status of {} fleet nodes", names.len());
        colmena
            .status(self.context, &request)
            .map_err(FleetProblem::Colmena)
    }
}

#[cfg(test)]
mod tests;
