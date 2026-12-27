mod after;
mod before;
mod checks;
mod review;
mod timer;
mod waves;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub use after::HealthReport;
use before::Before;
pub use checks::{NodeChecks, UnitCheck, UnitList};
use drakeflake_exec::LineSink;
use drakeflake_fleet::{
    ApplyRun, Colmena, DeployOptions, NodeName, NodeOptions, NodeProgress, Progress, RollbackGoal,
    RunEnd, Skipped, StorePath, UnitChanges,
};
pub use review::{ReviewRequest, Reviewed, review_deploy};

use super::records::RecordFile;
use super::{FleetMsg, FleetProblem, programs};
use crate::hub::argv::echo;
use crate::hub::busy::Busy;
use crate::hub::operations::{Exclusive, Operation, Outcome};
use crate::hub::{Hub, HubError, LoadGeneration, lock};

const CANCELLED: &str = "the deploy was cancelled before it started.";

pub type NodeStates = BTreeMap<String, NodeProgress>;

pub(super) type Report = Arc<dyn Fn(FleetMsg) + Send + Sync>;

/// Nodes that passed the sheet's checks with their own options, and the run-wide options the user confirmed.
#[derive(Debug, Clone)]
pub struct DeployRequest {
    pub nodes: Vec<(NodeName, NodeOptions)>,
    pub options: DeployOptions,
}

struct Deploy<'a> {
    dir: &'a Path,
    nodes: &'a [NodeName],
    runs: &'a [ApplyRun],
    records: Option<&'a RecordFile>,
    /// The nodes whose hive sets `buildOnTarget`. Only a review needs them.
    hive_on_node: &'a BTreeSet<String>,
}

impl Deploy<'_> {
    /// The nodes whose goal changes what they run, so they get a roll back record first.
    fn recorded(&self) -> Vec<(NodeName, RollbackGoal)> {
        self.runs
            .iter()
            .filter_map(|run| Some((run, RollbackGoal::try_from(run.options.goal).ok()?)))
            .flat_map(|(run, goal)| run.nodes.iter().map(move |name| (name.clone(), goal)))
            .collect()
    }

    fn options_of(&self, name: &str) -> Option<NodeOptions> {
        self.runs
            .iter()
            .find(|run| run.nodes.iter().any(|node| node.as_str() == name))
            .map(|run| run.options)
    }
}

/// What the runs of `colmena apply` did: the outcome, each node's last state and the systems built.
#[derive(Debug)]
struct Applied {
    outcome: Outcome,
    states: NodeStates,
    built: BTreeMap<String, StorePath>,
    /// What a dry activation says about the units of each node.
    units: BTreeMap<String, UnitChanges>,
    /// Nodes that never activated the new system, or that confirmed their way back.
    untouched: BTreeSet<String>,
}

impl Applied {
    fn waiting(nodes: &[NodeName]) -> Self {
        Self {
            outcome: Outcome::Succeeded,
            states: Progress::new(nodes).nodes().clone(),
            built: BTreeMap::new(),
            units: BTreeMap::new(),
            untouched: BTreeSet::new(),
        }
    }

    fn skip<'a>(&mut self, nodes: impl IntoIterator<Item = &'a NodeName>, why: Skipped) {
        for name in nodes {
            self.untouched.insert(name.as_str().to_owned());
            self.states
                .insert(name.as_str().to_owned(), NodeProgress::NotStarted(why));
        }
    }
}

impl Exclusive {
    fn deploy(&self, deploy: &Deploy<'_>, report: &Report) -> Outcome {
        report(FleetMsg::Progress(
            Progress::new(deploy.nodes).nodes().clone(),
        ));

        match self.deploy_colmena(deploy.dir) {
            Ok(colmena) => self.deploy_with(&colmena, deploy, report),
            Err(problem) => {
                self.deploy_refused(deploy, &format!("cannot deploy. {problem}"), report)
            }
        }
    }

    fn deploy_with(&self, colmena: &Colmena, deploy: &Deploy<'_>, report: &Report) -> Outcome {
        // A goal that changes what a node runs first records what it ran, so it can go back.
        let recorded = deploy.recorded();
        let before = if recorded.is_empty() {
            Before::default()
        } else {
            match self.record_before(colmena, deploy, &recorded, report) {
                Ok(before) => before,
                Err(refusal) => return self.deploy_refused(deploy, &refusal, report),
            }
        };

        if self.is_cancelled() {
            let all = deploy
                .nodes
                .iter()
                .map(|name| name.as_str().to_owned())
                .collect();

            self.put_records_back(deploy, before, &all, report);
            return self.deploy_refused(deploy, CANCELLED, report);
        }

        let (applied, health) = self.deploy_waves(colmena, deploy, &before, report);
        self.put_records_back(deploy, before, &applied.untouched, report);

        report(FleetMsg::Health(health));
        report(FleetMsg::Deployed(applied.outcome));
        applied.outcome
    }

    fn deploy_refused(&self, deploy: &Deploy<'_>, why: &str, report: &Report) -> Outcome {
        self.console().error(format!("Fleet: {why}"));

        let mut progress = Progress::new(deploy.nodes);
        progress.finish(RunEnd::Failed);
        report(FleetMsg::Progress(progress.nodes().clone()));

        let outcome = self.stopped_early();
        report(FleetMsg::Deployed(outcome));
        outcome
    }

    pub(super) fn deploy_colmena(&self, dir: &Path) -> Result<Colmena, FleetProblem> {
        let settings = self.session().fleet_settings();

        programs(self.nix(), self.console(), &settings)
            .colmena(dir)
            .map(|found| found.colmena)
    }

    /// The runs go one after the other. One that fails or is cancelled leaves the later ones unstarted.
    fn apply(&self, colmena: &Colmena, deploy: &Deploy<'_>, report: &Report) -> Applied {
        let mut applied = Applied::waiting(deploy.nodes);

        for run in deploy.runs {
            let skipped = match applied.outcome {
                Outcome::Succeeded if self.is_cancelled() => Some(Skipped::Cancelled),
                Outcome::Succeeded => None,
                Outcome::Failed => Some(Skipped::EarlierRunFailed),
                Outcome::Cancelled => Some(Skipped::Cancelled),
            };

            if let Some(why) = skipped {
                applied.skip(&run.nodes, why);

                if why == Skipped::Cancelled {
                    applied.outcome = Outcome::Cancelled;
                }

                continue;
            }

            let ran = self.apply_run(
                colmena,
                deploy.dir,
                run,
                &with_others(report, &applied.states),
            );

            applied.outcome = ran.outcome;
            applied.states.extend(ran.states);
            applied.built.extend(ran.built);
            applied.units.extend(ran.units);
            applied.untouched.extend(ran.untouched);
        }

        report(FleetMsg::Progress(applied.states.clone()));
        applied
    }

    /// One `colmena apply`. The exit code decides its outcome, the lines only move each node along.
    fn apply_run(&self, colmena: &Colmena, dir: &Path, run: &ApplyRun, report: &Report) -> Applied {
        let progress = Progress::new(&run.nodes).with_goal(run.options.goal);
        let progress = if run.options.reboot {
            progress.with_reboot()
        } else {
            progress
        };

        let progress = Arc::new(Mutex::new(progress));
        let program = colmena.program().as_os_str();
        let args: Vec<OsString> = run.args.iter().map(OsString::from).collect();

        self.console().log(echo(program, &args));

        let tap = {
            let progress = Arc::clone(&progress);
            let report = Arc::clone(report);

            LineSink::new(move |line| {
                let changed = {
                    let mut progress = lock(&progress);
                    progress.observe(line).then(|| progress.nodes().clone())
                };

                if let Some(states) = changed {
                    report(FleetMsg::Progress(states));
                }
            })
        };

        let outcome = self.stream_pty_lines(program, &args, dir, tap);

        let end = match outcome {
            Outcome::Succeeded => RunEnd::Succeeded,
            Outcome::Failed => RunEnd::Failed,
            Outcome::Cancelled => RunEnd::Cancelled,
        };

        let mut progress = lock(&progress);
        progress.finish(end);

        Applied {
            outcome,
            states: progress.nodes().clone(),
            built: progress.built().clone(),
            units: progress.units(),
            untouched: progress.never_activated().map(str::to_owned).collect(),
        }
    }
}

/// Runs each `colmena apply` of the deploy in the pty, all inside the one exclusive operation.
/// colmena evaluates the files on disk, so unsaved changes refuse the deploy.
pub fn deploy(owner: &Arc<Hub>, request: &DeployRequest) -> Result<(), HubError> {
    let dir = deploy_dir(owner)?;
    let runs = drakeflake_fleet::apply_runs(&request.nodes, &request.options)
        .map_err(|error| HubError::invalid(error.to_string()))?;

    let nodes: Vec<NodeName> = runs.iter().flat_map(|run| run.nodes.clone()).collect();

    let report = reporter(owner, owner.session().generation());
    let records = RecordFile::for_hub(owner.caches());

    log::info!(
        "deploying {} fleet nodes in {} colmena runs",
        nodes.len(),
        runs.len()
    );

    owner.spawn_exclusive(Operation::FleetDeploy, move |run| {
        let _busy = Busy::with_fleet();
        let deploy = Deploy {
            dir: &dir,
            nodes: &nodes,
            runs: &runs,
            records: records.as_ref(),
            hive_on_node: &BTreeSet::new(),
        };

        run.deploy(&deploy, &report)
    })
}

/// The folder colmena runs in. Unsaved changes refuse it, since colmena reads the files on disk.
pub(super) fn deploy_dir(owner: &Arc<Hub>) -> Result<PathBuf, HubError> {
    let target = owner.target().ok_or(HubError::NoTarget)?;
    let dir = target.local_dir().ok_or(HubError::NoLocalFlake)?;
    let unsaved = owner.session().unsaved_changes();

    if unsaved > 0 {
        return Err(HubError::invalid(unsaved_refusal(unsaved)));
    }

    Ok(dir)
}

/// Posts to the Fleet page only while the flake that was deployed is still the loaded one.
pub(super) fn reporter(owner: &Arc<Hub>, generation: LoadGeneration) -> Report {
    let hub = Arc::clone(owner);

    Arc::new(move |message| {
        hub.session().post_if_current(generation, || {
            hub.mail().fleet.post(message);
        });
    })
}

/// The progress of one run, sent with the states the earlier runs left, so no row loses its state.
fn with_others(report: &Report, others: &NodeStates) -> Report {
    let report = Arc::clone(report);
    let others = others.clone();

    Arc::new(move |message| {
        if let FleetMsg::Progress(states) = message {
            let mut all = others.clone();
            all.extend(states);
            report(FleetMsg::Progress(all));
        } else {
            report(message);
        }
    })
}

fn unsaved_refusal(count: usize) -> String {
    let changes = if count == 1 {
        "1 unsaved change".to_owned()
    } else {
        format!("{count} unsaved changes")
    };

    format!(
        "There are {changes}. colmena deploys the flake as it is on disk, so save or discard them first."
    )
}

#[cfg(test)]
mod tests;
