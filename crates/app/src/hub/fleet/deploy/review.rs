//! Review changes: builds the nodes of a deploy and compares each built system with the running one.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use drakeflake_fleet::{
    BuildOnTarget, BuiltOn, Colmena, Goal, NodeName, NodeOptions, NodeProgress, NotComparable,
    Reach, RemoteDiff, Review, ReviewSystems, StorePath, apply_runs, review,
};

use super::super::FleetMsg;
use super::super::check::NodeCheck;
use super::super::status::write_ssh_config;
use super::checks::{Asked, Built, NodeChecks, UnitList};
use super::{Applied, Deploy, DeployRequest, Report, deploy_dir, reporter};
use crate::hub::operations::{Exclusive, Outcome, Reporting};
use crate::hub::{Hub, HubError};

/// What the review found for each node, and how its build ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reviewed {
    pub outcome: Outcome,
    pub nodes: BTreeMap<String, Review>,
    pub checks: BTreeMap<String, NodeChecks>,
}

/// A deploy to look at before it runs.
#[derive(Debug, Clone)]
pub struct ReviewRequest {
    pub deploy: DeployRequest,
    /// The nodes whose hive sets `buildOnTarget`.
    pub hive_on_node: BTreeSet<String>,
    pub units: UnitList,
}

impl Exclusive {
    pub(super) fn review(
        &self,
        deploy: &Deploy<'_>,
        asked: &Asked<'_>,
        report: &Report,
    ) -> Outcome {
        report(FleetMsg::ReviewProgress(
            drakeflake_fleet::Progress::new(deploy.nodes)
                .nodes()
                .clone(),
        ));

        let (outcome, nodes, checks) = match self.deploy_colmena(deploy.dir) {
            Ok(colmena) => {
                let applied = self.apply(&colmena, deploy, &as_review(report));
                let nodes = self.compare_built(&colmena, deploy, &applied, report);

                let checks = self.check_built(
                    &colmena,
                    &Built {
                        deploy,
                        applied: &applied,
                    },
                    asked,
                    report,
                );

                (applied.outcome, nodes, checks)
            }
            Err(problem) => {
                self.console()
                    .error(format!("Fleet: cannot review the changes. {problem}"));
                let nodes = deploy
                    .nodes
                    .iter()
                    .map(|name| (name.as_str().to_owned(), Review::NotBuilt))
                    .collect();

                (self.stopped_early(), nodes, BTreeMap::new())
            }
        };

        report(FleetMsg::Reviewed(Reviewed {
            outcome,
            nodes,
            checks,
        }));
        outcome
    }

    /// Reads the running system of every node that built, then compares the two systems.
    pub(super) fn compare_built(
        &self,
        colmena: &Colmena,
        deploy: &Deploy<'_>,
        applied: &Applied,
        report: &Report,
    ) -> BTreeMap<String, Review> {
        let finished: Vec<String> = applied
            .states
            .iter()
            .filter(|(name, state)| {
                **state == NodeProgress::Done && applied.built.contains_key(*name)
            })
            .map(|(name, _)| name.clone())
            .collect();

        let running = if finished.is_empty() || self.is_cancelled() {
            BTreeMap::new()
        } else {
            self.running_systems(colmena, deploy.dir, &finished, report)
        };

        deploy
            .nodes
            .iter()
            .map(|node| {
                let name = node.as_str();
                let found = match (applied.states.get(name), applied.built.get(name)) {
                    (Some(NodeProgress::Done), Some(built)) => {
                        let systems = ReviewSystems {
                            running: running.get(name),
                            built,
                            built_on: built_on(deploy, name),
                            here: &|path| Path::new(path.as_str()).exists(),
                        };

                        self.compare_node(colmena, deploy, node, &systems)
                    }
                    (Some(NodeProgress::Failed(_)), _) => Review::BuildFailed,
                    _ => Review::NotBuilt,
                };

                (name.to_owned(), found)
            })
            .collect()
    }

    /// Compares here when both systems are in this store, else on the node when it built its own.
    fn compare_node(
        &self,
        colmena: &Colmena,
        deploy: &Deploy<'_>,
        node: &NodeName,
        systems: &ReviewSystems<'_>,
    ) -> Review {
        let context = self.nix().context();

        match (review(context, deploy.dir, systems), systems.running) {
            (Review::NotComparable(NotComparable::BuiltElsewhere(_)), Some(running)) => {
                let settings = self.hub().session().fleet_settings();
                let ssh_config = write_ssh_config(&settings);

                colmena.review_on_node(
                    context,
                    &RemoteDiff {
                        flake_dir: deploy.dir,
                        node,
                        running,
                        built: systems.built,
                        timeout: settings.status_timeout(),
                        ssh_config: ssh_config.as_deref(),
                    },
                )
            }
            (found, _) => found,
        }
    }

    fn running_systems(
        &self,
        colmena: &Colmena,
        dir: &Path,
        names: &[String],
        report: &Report,
    ) -> BTreeMap<String, StorePath> {
        let check = NodeCheck {
            colmena,
            dir,
            nix: self.nix(),
            when: "of the review",
        };

        self.check_nodes(&check, names, report)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(name, reach)| match reach {
                Reach::Online(found) => Some((name, found.current?)),
                Reach::Offline(_) | Reach::Failed(..) => None,
            })
            .collect()
    }
}

/// Without a flag colmena follows the hive's `buildOnTarget`, whose default builds here.
fn built_on(deploy: &Deploy<'_>, name: &str) -> BuiltOn {
    match deploy
        .options_of(name)
        .map(|options| options.build_on_target)
    {
        Some(BuildOnTarget::Always) => BuiltOn::Node,
        Some(BuildOnTarget::Hive) | None if deploy.hive_on_node.contains(name) => BuiltOn::Node,
        Some(BuildOnTarget::Hive | BuildOnTarget::Never) | None => BuiltOn::ThisMachine,
    }
}

/// The nodes with the goal build, grouped only by where they build. Keys only builds nothing.
pub(super) fn build_only(nodes: &[(NodeName, NodeOptions)]) -> Vec<(NodeName, NodeOptions)> {
    nodes
        .iter()
        .filter(|(_, options)| options.goal != Goal::UploadKeys)
        .map(|(name, options)| (name.clone(), building(options.build_on_target)))
        .collect()
}

const fn building(build_on_target: BuildOnTarget) -> NodeOptions {
    NodeOptions {
        goal: Goal::Build,
        build_on_target,
        upload_keys: true,
        reboot: false,
        substitute: true,
        gzip: true,
        force_replace_unknown_profiles: false,
    }
}

/// The build moves the review along without touching the deploy tags of the rows.
pub(super) fn as_review(report: &Report) -> Report {
    let report = Arc::clone(report);

    Arc::new(move |message| {
        if let FleetMsg::Progress(states) = message {
            report(FleetMsg::ReviewProgress(states));
        } else {
            report(message);
        }
    })
}

/// Builds the nodes of `request` with the goal build in the one operation slot, and compares.
/// colmena evaluates the files on disk, so unsaved changes refuse the review as they refuse a deploy.
pub fn review_deploy(owner: &Arc<Hub>, request: ReviewRequest) -> Result<(), HubError> {
    let dir = deploy_dir(owner)?;
    let nodes = build_only(&request.deploy.nodes);
    let runs = apply_runs(&nodes, &request.deploy.options.all_at_once())
        .map_err(|error| HubError::invalid(error.to_string()))?;

    let names: Vec<NodeName> = runs.iter().flat_map(|run| run.nodes.clone()).collect();
    let report = reporter(owner, owner.session().generation());

    log::info!("reviewing the changes of {} fleet nodes", names.len());

    owner.spawn_exclusive("fleet-review", Reporting::Shown, move |run| {
        let deploy = Deploy {
            dir: &dir,
            nodes: &names,
            runs: &runs,
            records: None,
            hive_on_node: &request.hive_on_node,
        };

        let asked = Asked {
            nodes: &request.deploy.nodes,
            options: &request.deploy.options,
            units: request.units,
        };

        run.review(&deploy, &asked, &report)
    })
}
