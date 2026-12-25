use std::collections::BTreeSet;

use drakeflake_fleet::{
    Activation, ApplyRun, DeployOptions, Node, NodeName, NodeOptions, NodeProgress, Skipped,
    apply_runs, shell_quote,
};
use serde::Deserialize as _;
use serde_json::{Map, Value, json};

use super::bootstrap::LastBootstrap;
use super::rollback::LastRollback;
use super::settings::{deploy_option_refusal, whole_numbers};
use super::upkeep::LastUpkeep;
use super::{FleetModel, Phase};
use crate::hub::fleet::{DeployRequest, NodeStates};
use crate::hub::{Outcome, fleet};

/// The sheet names colmena by its command name. The program that runs is the one the status check uses.
const PROGRAM: &str = "colmena";
const NEXT_BOOT: &str = "next_boot";

/// Why the sheet leaves a node out. QML shows a sentence per word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LeftOut {
    DoesNotEvaluate,
    ThisMachine,
    LocalOnly,
    UnsafeName,
}

/// What the deploy sheet sends: the checked nodes (none means every node), the run-wide options,
/// and the per-node options it changed by node name. `next_boot` in the options marks a deploy that
/// activates nothing now, so no node takes its remembered goal or reboot and nothing is remembered.
#[derive(Debug, Clone, Copy)]
pub struct Sheet<'a> {
    pub names: &'a Value,
    pub options: &'a Value,
    pub nodes: &'a Value,
}

/// What the sheet shows before the user confirms, and what a confirmed deploy runs.
struct Plan {
    /// Each deployable node with its own options.
    nodes: Vec<(NodeName, NodeOptions)>,
    left_out: Vec<(String, LeftOut)>,
    options: Result<DeployOptions, String>,
}

impl<'a> Sheet<'a> {
    pub const fn new(names: &'a Value, options: &'a Value, nodes: &'a Value) -> Self {
        Self {
            names,
            options,
            nodes,
        }
    }

    pub(super) fn is_next_boot(&self) -> bool {
        self.options.get(NEXT_BOOT).and_then(Value::as_bool) == Some(true)
    }

    fn run_wide(&self) -> Value {
        let mut options = whole_numbers(self.options);

        if let Value::Object(fields) = &mut options {
            fields.remove(NEXT_BOOT);
        }

        options
    }
}

impl LeftOut {
    const fn word(self) -> &'static str {
        match self {
            Self::DoesNotEvaluate => "does_not_evaluate",
            Self::ThisMachine => "this_machine",
            Self::LocalOnly => "local_only",
            Self::UnsafeName => "unsafe_name",
        }
    }
}

impl FleetModel {
    /// The node that is this machine uses the normal Apply flow, never a deploy from this page.
    fn deploy_name(&self, node: &Node) -> Result<NodeName, LeftOut> {
        if node.broken.is_some() {
            Err(LeftOut::DoesNotEvaluate)
        } else if node.is_this_machine(self.local_host.as_deref()) {
            Err(LeftOut::ThisMachine)
        } else if node.target().is_none() {
            Err(LeftOut::LocalOnly)
        } else {
            node.name.parse().map_err(|_refused| LeftOut::UnsafeName)
        }
    }

    /// A roll back reaches a node the same way, so it is offered for the same nodes.
    pub(super) fn deployable(&self, node: &Node) -> bool {
        self.deploy_name(node).is_ok()
    }

    /// `names` empty means every node. Names that are not in the hive are dropped. Names that cannot
    /// be read refuse the plan, since they must not turn into every node.
    fn plan(&self, sheet: &Sheet<'_>) -> Plan {
        let asked = match BTreeSet::<String>::deserialize(sheet.names) {
            Ok(asked) => asked,
            Err(error) => {
                return Plan {
                    nodes: Vec::new(),
                    left_out: Vec::new(),
                    options: Err(format!("The checked nodes cannot be read: {error}.")),
                };
            }
        };

        let run_wide = sheet.run_wide();
        let mut deployed = Vec::new();
        let mut plan = Plan {
            nodes: Vec::new(),
            left_out: Vec::new(),
            options: DeployOptions::deserialize(&run_wide)
                .map_err(|error| deploy_option_refusal(&error)),
        };

        for node in self
            .nodes
            .iter()
            .filter(|node| asked.is_empty() || asked.contains(&node.name))
        {
            match self.deploy_name(node) {
                Ok(name) => deployed.push(name),
                Err(reason) => plan.left_out.push((node.name.clone(), reason)),
            }
        }

        let nodes: Result<Vec<(NodeName, NodeOptions)>, String> = deployed
            .into_iter()
            .map(|name| {
                let options = self.node_options(name.as_str(), &run_wide, sheet)?;
                Ok((name, options))
            })
            .collect();

        match nodes {
            Ok(nodes) => plan.nodes = nodes,
            Err(refusal) => plan.options = plan.options.and(Err(refusal)),
        }

        plan
    }

    pub(super) fn plan_json(&self, sheet: &Sheet<'_>) -> Value {
        let plan = self.plan(sheet);
        let runs = plan
            .options
            .as_ref()
            .ok()
            .and_then(|chosen| apply_runs(&plan.nodes, chosen).ok())
            .unwrap_or_default();

        let left_out: Vec<Value> = plan
            .left_out
            .iter()
            .map(|(name, reason)| json!({ "name": name, "reason": reason.word() }))
            .collect();

        let node_options = plan.options.as_ref().map_or_else(
            |_| json!([]),
            |chosen| self.node_options_json(&plan.nodes, chosen),
        );

        json!({
            "nodes": plan.nodes.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(),
            "node_options": node_options,
            "runs": runs.len(),
            "waves": waves(&runs),
            "guarded": guarded(&runs),
            "left_out": left_out,
            "command": commands(&runs),
            "error": plan.options.as_ref().err().cloned().unwrap_or_default(),
            "unsaved": self.hub.unsaved_changes(),
        })
    }

    /// Saves what the sheet shows without a deploy, as when it is closed with changed options.
    pub(super) fn remember_sheet(&self, sheet: &Sheet<'_>) -> String {
        let plan = self.plan(sheet);

        match &plan.options {
            Ok(_) if sheet.is_next_boot() => String::new(),
            Ok(chosen) => {
                self.remember(chosen, &plan.nodes);
                String::new()
            }
            Err(refusal) => refusal.clone(),
        }
    }

    /// What a confirmed deploy of the sheet runs, or why it cannot.
    pub(super) fn request(&self, sheet: &Sheet<'_>) -> Result<DeployRequest, String> {
        let plan = self.plan(sheet);

        plan.options.map(|options| DeployRequest {
            nodes: plan.nodes,
            options,
        })
    }

    /// Returns why nothing started, or an empty text.
    pub(super) fn start_deploy(&mut self, sheet: &Sheet<'_>) -> String {
        if self.deploying {
            return String::new();
        }

        // Rows kept over a reload can name nodes the flake no longer has.
        if self.phase != Phase::Ready {
            return "The hive is being read. Deploy once the node list is ready.".to_owned();
        }

        let request = match self.request(sheet) {
            Ok(request) => request,
            Err(refusal) => return refusal,
        };

        let waiting: NodeStates = request
            .nodes
            .iter()
            .map(|(name, _)| (name.as_str().to_owned(), NodeProgress::Waiting))
            .collect();

        match fleet::deploy(&self.hub, &request) {
            Ok(()) => {
                if !sheet.is_next_boot() {
                    self.remember(&request.options, &request.nodes);
                }

                self.forget_results();
                self.goals = request
                    .nodes
                    .iter()
                    .map(|(name, options)| (name.as_str().to_owned(), options.goal))
                    .collect();
                self.deploying = true;
                self.progress = waiting;
                self.health.clear();
                self.unrecorded.clear();
                self.state_changed();
                String::new()
            }
            Err(error) => error.to_string(),
        }
    }

    pub(super) fn forget_results(&mut self) {
        self.deploy_result = "";

        if !self.rollback_running() {
            self.rollback = LastRollback::default();
        }

        if !self.bootstrap_running() {
            self.bootstrap = LastBootstrap::default();
        }

        if !self.upkeep.is_running() {
            self.upkeep = LastUpkeep::default();
        }
    }

    pub(super) fn take_progress(&mut self, states: NodeStates) {
        self.progress = states;
    }

    /// The deploy is over and its nodes were checked again.
    pub(super) fn take_deployed(&mut self, outcome: Outcome) {
        self.deploying = false;
        self.deploy_result = outcome_word(outcome);

        let refusal = self.compare_after_deploy();

        if !refusal.is_empty() {
            self.comparing.fail((), &refusal);
        }
    }

    pub(super) fn deploy_columns(&self, node: &Node) -> Map<String, Value> {
        let progress = self.progress.get(&node.name);
        let error = match progress {
            Some(NodeProgress::Failed(Some(error))) => error.as_str(),
            Some(_) | None => "",
        };

        let skipped = match progress {
            Some(NodeProgress::NotStarted(Skipped::EarlierRunFailed)) => "earlier_run_failed",
            Some(NodeProgress::NotStarted(Skipped::UnhealthyWave)) => "unhealthy_wave",
            Some(NodeProgress::NotStarted(Skipped::NotActivated)) => "not_activated",
            Some(NodeProgress::NotStarted(Skipped::Cancelled)) => "cancelled",
            Some(_) | None => "",
        };

        let mut columns = Map::new();
        columns.insert("deployable".into(), json!(self.deployable(node)));
        columns.insert(
            "deploy".into(),
            json!(progress.map_or("", NodeProgress::word)),
        );
        columns.insert("deploy_goal".into(), json!(self.goals.get(&node.name)));
        columns.insert("deploy_error".into(), json!(error));
        columns.insert("deploy_skipped".into(), json!(skipped));
        columns
    }
}

pub(super) const fn outcome_word(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Succeeded => "succeeded",
        Outcome::Failed => "failed",
        Outcome::Cancelled => "cancelled",
    }
}

/// One line per colmena run. A review keeps the text to see that the sheet changed since.
pub(super) fn commands(runs: &[ApplyRun]) -> String {
    runs.iter()
        .flat_map(|run| {
            let keys = match &run.activation {
                Activation::SafetyTimer { keys } => keys.as_ref(),
                Activation::Colmena => None,
            };

            core::iter::once(&run.args).chain(keys)
        })
        .map(|args| command_line(PROGRAM, args))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The node names of each wave, in the order the waves start.
fn waves(runs: &[ApplyRun]) -> Vec<Vec<&str>> {
    runs.chunk_by(|left, right| left.wave == right.wave)
        .map(names)
        .collect()
}

/// The nodes that go back by themselves unless they are healthy.
fn guarded(runs: &[ApplyRun]) -> Vec<&str> {
    runs.iter()
        .filter(|run| run.activation != Activation::Colmena)
        .flat_map(|run| names(core::slice::from_ref(run)))
        .collect()
}

fn names(runs: &[ApplyRun]) -> Vec<&str> {
    runs.iter()
        .flat_map(|run| run.nodes.iter().map(NodeName::as_str))
        .collect()
}

/// The argv as one line the user could paste into a shell.
pub(super) fn command_line(program: &str, args: &[String]) -> String {
    if args.is_empty() {
        return String::new();
    }

    let plain = |word: &str| {
        !word.is_empty()
            && word
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || ",._/:@=+-".contains(ch))
    };

    core::iter::once(program.to_owned())
        .chain(args.iter().map(|word| {
            if plain(word) {
                word.clone()
            } else {
                shell_quote(word)
            }
        }))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests;
