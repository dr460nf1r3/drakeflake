//! The safety timer of a switch: each node activates its new system in a unit of its own and goes
//! back unless the app says over a new connection that it is healthy.

use core::time::Duration;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use drakeflake_fleet::{
    Activation, ApplyRun, Colmena, Goal, GuardAnswer, GuardRequest, GuardStep, Health, NodeName,
    NodeOptions, NodeProgress, Skipped,
};

use super::super::check::NodeCheck;
use super::super::status::write_ssh_config;
use super::after::HealthReport;
use super::{Applied, Deploy, Report, with_others};
use crate::hub::fleet::FleetMsg;
use crate::hub::operations::{Exclusive, Outcome};

/// colmena evaluates the hive for the last health check and once more for the answer.
const ANSWER_ALLOWANCE: Duration = Duration::from_mins(2);
/// The nodes of a wave end their activation at different times, and the health check waits for
/// the last one while the timers of the others run. Each group of [`STARTS_AT_ONCE`] adds this.
const SPREAD_ALLOWANCE: Duration = Duration::from_mins(2);
const ACTIVATION_LIMIT: Duration = Duration::from_mins(10);
/// One wait of the script. A connection that hangs since the activation is dropped after it.
const AWAIT_ONCE: Duration = Duration::from_mins(1);
const KEEP_LIMIT: Duration = Duration::from_secs(30);
const RETRY_EVERY: Duration = Duration::from_secs(5);
/// Each start is a colmena of its own, which evaluates the hive.
const STARTS_AT_ONCE: usize = 4;

/// The nodes of one wave whose timer runs.
pub struct Timers<'a> {
    run: &'a Exclusive,
    colmena: &'a Colmena,
    wave: &'a Deploy<'a>,
    report: &'a Report,
    ssh_config: Option<PathBuf>,
    nodes: Vec<NodeName>,
    wait: Duration,
}

impl<'a> Timers<'a> {
    /// Uploads the keys and activates the new system of every node with a timer. Returns once the
    /// activations ended.
    pub(super) fn start(
        run: &'a Exclusive,
        colmena: &'a Colmena,
        wave: &'a Deploy<'a>,
        applied: &mut Applied,
        report: &'a Report,
    ) -> Self {
        let nodes: Vec<NodeName> = wave
            .runs
            .iter()
            .filter(|each| each.activation != Activation::Colmena)
            .flat_map(|each| each.nodes.clone())
            .collect();

        let settings = run.session().fleet_settings();
        let mut timers = Self {
            run,
            colmena,
            wave,
            report,
            ssh_config: write_ssh_config(&settings),
            wait: settings.health_timeout() + ANSWER_ALLOWANCE + spread(nodes.len()),
            nodes,
        };

        if timers.nodes.is_empty() {
            return timers;
        }

        if applied.outcome == Outcome::Succeeded {
            timers.upload_keys(applied);
        }

        if applied.outcome == Outcome::Succeeded {
            timers.activate(applied);
        } else {
            timers.leave_out(applied);
        }

        timers
    }

    fn leave_out(&mut self, applied: &mut Applied) {
        let why = if self.run.is_cancelled() {
            Skipped::Cancelled
        } else {
            Skipped::NotActivated
        };

        applied
            .untouched
            .extend(self.nodes.iter().map(|name| name.as_str().to_owned()));
        self.nodes
            .retain(|name| applied.states.get(name.as_str()) == Some(&NodeProgress::Done));
        applied.skip(&self.nodes, why);
        self.nodes.clear();
        self.tell(applied);
    }

    fn activate(&mut self, applied: &mut Applied) {
        for name in &self.nodes {
            set(applied, name.as_str(), NodeProgress::Activating);
        }

        self.tell(applied);
        self.run.console().log(format!(
            "Fleet: activating {} with a safety timer. A node goes back to its previous system unless it is healthy within {} seconds.",
            joined(&self.nodes),
            self.wait.as_secs()
        ));

        let started = self.start_each(applied);

        let cancelled = self.run.is_cancelled();

        for (name, answer) in self.nodes.iter().zip(&started) {
            let state = match answer {
                GuardAnswer::Done(_) => NodeProgress::Done,
                GuardAnswer::Refused(_) if cancelled => NodeProgress::Stopped,
                GuardAnswer::Refused(why) => {
                    applied.outcome = Outcome::Failed;
                    NodeProgress::Failed(why.clone())
                }
            };

            set(applied, name.as_str(), state);
        }

        if cancelled {
            self.leave_unanswered(applied);
            return;
        }

        self.nodes
            .retain(|name| applied.states.get(name.as_str()) == Some(&NodeProgress::Done));

        let console = self.run.console();

        for (name, answer) in self.ask(&self.nodes, GuardStep::Await(AWAIT_ONCE), ACTIVATION_LIMIT)
        {
            match answer {
                GuardAnswer::Done(said) => {
                    for line in said {
                        console.log(format!("{name} | {line}"));
                    }
                }
                GuardAnswer::Refused(why) => console.warn(format!(
                    "Fleet: {name} did not say that its activation ended. {}",
                    why.unwrap_or_default()
                )),
            }
        }
    }

    /// Healthy nodes keep the new system. The others go back, and their rows are read again.
    pub(super) fn settle(mut self, health: &HealthReport, applied: &mut Applied) {
        if self.nodes.is_empty() {
            return;
        }

        if self.run.is_cancelled() {
            self.leave_unanswered(applied);
            return;
        }

        let (healthy, others): (Vec<NodeName>, Vec<NodeName>) = self
            .nodes
            .iter()
            .cloned()
            .partition(|name| health.nodes.get(name.as_str()) == Some(&Health::Healthy));

        let kept = self
            .ask(&healthy, GuardStep::Keep, KEEP_LIMIT)
            .into_iter()
            .filter_map(|(name, answer)| match answer {
                GuardAnswer::Done(_) => None,
                GuardAnswer::Refused(why) => Some((name, not_kept(why))),
            });

        let returned = self
            .ask(&others, GuardStep::Back(AWAIT_ONCE), self.wait)
            .into_iter()
            .map(|(name, answer)| {
                if matches!(answer, GuardAnswer::Done(_)) {
                    applied.untouched.insert(name.clone());
                }

                (name, went_back(answer))
            })
            .collect::<Vec<_>>();

        for (name, why) in kept.chain(returned) {
            self.run.console().error(format!("Fleet: {name}: {why}"));
            set(applied, &name, NodeProgress::Failed(Some(why)));
            applied.outcome = Outcome::Failed;
        }

        self.tell(applied);
        self.read_again();
    }

    /// After a cancel each node whose timer started goes back by itself. Whether it started is not
    /// known for a node that was asked to start at that moment.
    fn leave_unanswered(&mut self, applied: &mut Applied) {
        for name in &self.nodes {
            set(applied, name.as_str(), NodeProgress::Stopped);
        }

        applied.outcome = Outcome::Cancelled;
        self.tell(applied);
        self.run.console().warn(format!(
            "Fleet: cancelled, so {} got no answer. A node that runs the new system goes back to the previous one within {} seconds.",
            joined(&self.nodes),
            self.wait.as_secs()
        ));
        self.nodes.clear();
    }

    /// The rows still show the state from before the answer. A cancelled check leaves it.
    fn read_again(&self) {
        let names: Vec<String> = self
            .nodes
            .iter()
            .map(|name| name.as_str().to_owned())
            .collect();

        let check = NodeCheck {
            colmena: self.colmena,
            dir: self.wave.dir,
            nix: self.run.nix(),
            when: "after the safety timer",
        };

        self.run.check_nodes(&check, &names, self.report).ok();
    }

    /// colmena uploads every key in one step, also those meant for after the activation.
    fn upload_keys(&self, applied: &mut Applied) {
        let runs: Vec<ApplyRun> = self
            .wave
            .runs
            .iter()
            .filter_map(|run| match &run.activation {
                Activation::SafetyTimer { keys: Some(args) } => Some(ApplyRun {
                    options: NodeOptions {
                        goal: Goal::UploadKeys,
                        ..run.options
                    },
                    args: args.clone(),
                    ..run.clone()
                }),
                Activation::SafetyTimer { keys: None } | Activation::Colmena => None,
            })
            .collect();

        if runs.is_empty() {
            return;
        }

        let nodes: Vec<NodeName> = runs.iter().flat_map(|run| run.nodes.clone()).collect();
        let keys = Deploy {
            nodes: &nodes,
            runs: &runs,
            ..*self.wave
        };

        let uploaded = self.run.apply(
            self.colmena,
            &keys,
            &with_others(self.report, &applied.states),
        );

        applied.outcome = uploaded.outcome;
        applied.states.extend(uploaded.states);
    }

    /// Each node gets a system of its own, so each needs a command of its own.
    fn start_each(&self, applied: &Applied) -> Vec<GuardAnswer> {
        let context = self.run.nix().context();
        let (colmena, wait) = (self.colmena, self.wait);
        let start = &|request: GuardRequest<'_>, name: &NodeName| {
            let Some(system) = applied.built.get(name.as_str()) else {
                return GuardAnswer::Refused(Some("colmena named no built system".to_owned()));
            };

            colmena
                .guard(context, &request, GuardStep::Start { system, wait })
                .remove(name.as_str())
                .unwrap_or(GuardAnswer::Refused(None))
        };

        self.nodes
            .chunks(STARTS_AT_ONCE)
            .flat_map(|chunk| {
                std::thread::scope(|scope| {
                    #[expect(
                        clippy::needless_collect,
                        reason = "without it each start would wait for the one before"
                    )]
                    let running: Vec<_> = chunk
                        .iter()
                        .map(|name| {
                            let request = self.request(core::slice::from_ref(name));
                            scope.spawn(move || start(request, name))
                        })
                        .collect();

                    running
                        .into_iter()
                        .map(|thread| thread.join().unwrap_or(GuardAnswer::Refused(None)))
                        .collect::<Vec<_>>()
                })
            })
            .collect()
    }

    /// Asks again until every node did the step, the limit is over or the run is cancelled, since
    /// an activation can cut the connection.
    fn ask(
        &self,
        nodes: &[NodeName],
        step: GuardStep<'_>,
        limit: Duration,
    ) -> BTreeMap<String, GuardAnswer> {
        let mut answers = BTreeMap::new();
        let mut asked = nodes.to_vec();
        let deadline = Instant::now() + limit;

        while !asked.is_empty() {
            let context = self.run.nix().context();
            answers.extend(self.colmena.guard(context, &self.request(&asked), step));
            asked.retain(|name| !matches!(answers.get(name.as_str()), Some(GuardAnswer::Done(_))));

            if asked.is_empty() || Instant::now() >= deadline || !self.run.pause(RETRY_EVERY) {
                break;
            }
        }

        answers
    }

    fn request<'b>(&'b self, nodes: &'b [NodeName]) -> GuardRequest<'b> {
        GuardRequest {
            flake_dir: self.wave.dir,
            nodes,
            ssh_config: self.ssh_config.as_deref(),
        }
    }

    fn tell(&self, applied: &Applied) {
        (self.report)(FleetMsg::Progress(applied.states.clone()));
    }
}

pub(super) fn spread(nodes: usize) -> Duration {
    if nodes > 1 {
        let groups = u32::try_from(nodes.div_ceil(STARTS_AT_ONCE)).unwrap_or(u32::MAX);
        SPREAD_ALLOWANCE.saturating_mul(groups)
    } else {
        Duration::ZERO
    }
}

fn set(applied: &mut Applied, name: &str, state: NodeProgress) {
    applied.states.insert(name.to_owned(), state);
}

fn joined(nodes: &[NodeName]) -> String {
    nodes
        .iter()
        .map(NodeName::as_str)
        .collect::<Vec<_>>()
        .join(", ")
}

fn not_kept(why: Option<String>) -> String {
    format!(
        "healthy, but the new system was not made permanent. {}",
        why.unwrap_or_default()
    )
}

fn went_back(answer: GuardAnswer) -> String {
    match answer {
        GuardAnswer::Done(_) => {
            "not healthy, so the node went back to its previous system".to_owned()
        }
        GuardAnswer::Refused(why) => format!(
            "not healthy, and the node did not confirm that it went back to its previous system. {}",
            why.unwrap_or_default()
        ),
    }
}
