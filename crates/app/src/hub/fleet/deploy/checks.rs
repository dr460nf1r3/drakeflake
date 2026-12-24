//! The checks of a review: whether each node has room for its new system, and what NixOS would
//! do to its units.

use std::collections::{BTreeMap, BTreeSet};

use drakeflake_fleet::{
    BuiltSystem, Colmena, DeployOptions, Finding, Goal, NodeName, NodeOptions, NodeProgress,
    NodeRoom, RoomRequest, Skipped, UnitChanges, apply_runs, findings,
};

use super::super::status::write_ssh_config;
use super::review::as_review;
use super::{Applied, Deploy, Report, with_others};
use crate::hub::operations::{Exclusive, Outcome};

/// Whether a review copies the systems to the nodes for the list of units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitList {
    Ask,
    Skip,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitCheck {
    Changes(UnitChanges),
    /// The goal activates nothing, the list was not asked for, or the review ended before.
    NotAsked,
    /// The system does not fit on the node, so it was not copied there.
    NoRoom,
    /// The dry activation failed, with its last line.
    Failed(Option<String>),
    /// The dry activation of another node failed before this one was asked.
    OtherFailed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeChecks {
    pub findings: Vec<Finding>,
    pub units: UnitCheck,
}

/// What the sheet asked for. The runs of the review itself only build.
pub struct Asked<'a> {
    pub nodes: &'a [(NodeName, NodeOptions)],
    pub options: &'a DeployOptions,
    pub units: UnitList,
}

/// A review after its build.
pub struct Built<'a> {
    pub deploy: &'a Deploy<'a>,
    pub applied: &'a Applied,
}

impl Asked<'_> {
    /// The nodes whose goal touches units, as runs of a dry activation. It uploads no keys.
    fn dry_runs(&self, built: &Applied, full: &BTreeSet<&str>) -> Vec<(NodeName, NodeOptions)> {
        if self.units == UnitList::Skip {
            return Vec::new();
        }

        self.nodes
            .iter()
            .filter(|(name, options)| {
                matches!(options.goal, Goal::Switch | Goal::Test | Goal::DryActivate)
                    && built.states.get(name.as_str()) == Some(&NodeProgress::Done)
                    && !full.contains(name.as_str())
            })
            .map(|(name, options)| {
                let dry = NodeOptions {
                    goal: Goal::DryActivate,
                    upload_keys: false,
                    ..*options
                };

                (name.clone(), dry)
            })
            .collect()
    }
}

impl Exclusive {
    pub(super) fn check_built(
        &self,
        colmena: &Colmena,
        built: &Built<'_>,
        asked: &Asked<'_>,
        report: &Report,
    ) -> BTreeMap<String, NodeChecks> {
        let Built { deploy, applied } = *built;
        let found = self.room_findings(colmena, deploy, applied);
        let full: BTreeSet<&str> = found
            .iter()
            .filter(|(_, findings)| {
                findings
                    .iter()
                    .any(|finding| matches!(finding, Finding::StoreFull(_)))
            })
            .map(|(name, _)| name.as_str())
            .collect();

        let dry_nodes = asked.dry_runs(applied, &full);
        let runs = apply_runs(&dry_nodes, &asked.options.all_at_once()).unwrap_or_default();
        let names: Vec<NodeName> = dry_nodes.into_iter().map(|(name, _)| name).collect();

        let dry = self.apply(
            colmena,
            &Deploy {
                nodes: &names,
                runs: &runs,
                ..*deploy
            },
            &with_others(&as_review(report), &applied.states),
        );

        deploy
            .nodes
            .iter()
            .map(NodeName::as_str)
            .map(|name| {
                let units = if full.contains(name) {
                    UnitCheck::NoRoom
                } else {
                    units_of(&dry, name)
                };

                let findings = found.get(name).cloned().unwrap_or_default();
                (name.to_owned(), NodeChecks { findings, units })
            })
            .collect()
    }

    /// A node that builds its own system has none in this store, so nothing is known about it.
    fn room_findings(
        &self,
        colmena: &Colmena,
        deploy: &Deploy<'_>,
        applied: &Applied,
    ) -> BTreeMap<String, Vec<Finding>> {
        let context = self.nix().context();
        let built: BTreeMap<&str, BuiltSystem> = applied
            .built
            .iter()
            .filter(|(_, system)| std::path::Path::new(system.as_str()).exists())
            .filter_map(|(name, system)| {
                Some((
                    name.as_str(),
                    BuiltSystem::read(context, deploy.dir, system)?,
                ))
            })
            .collect();

        let nodes: Vec<NodeName> = deploy
            .nodes
            .iter()
            .filter(|name| built.contains_key(name.as_str()))
            .cloned()
            .collect();

        if nodes.is_empty() || self.is_cancelled() {
            return BTreeMap::new();
        }

        let sources = built
            .values()
            .flat_map(|system| &system.sources)
            .map(|source| source.path.clone())
            .collect();

        let settings = self.session().fleet_settings();
        let rooms: BTreeMap<String, NodeRoom> = colmena
            .room(
                context,
                &RoomRequest {
                    flake_dir: deploy.dir,
                    nodes: &nodes,
                    sources: &sources,
                    timeout: settings.status_timeout(),
                    ssh_config: write_ssh_config(&settings).as_deref(),
                },
            )
            .inspect_err(|error| {
                self.console().warn(format!(
                    "Fleet: cannot check the space on the nodes. {error}"
                ));
            })
            .unwrap_or_default();

        rooms
            .into_iter()
            .filter_map(|(name, room)| {
                let system = built.get(name.as_str())?;
                let found = findings(system, &room);
                Some((name, found))
            })
            .collect()
    }
}

fn units_of(dry: &Applied, name: &str) -> UnitCheck {
    if let Some(changes) = dry.units.get(name) {
        return UnitCheck::Changes(changes.clone());
    }

    match dry.states.get(name) {
        Some(NodeProgress::Failed(why)) => UnitCheck::Failed(why.clone()),
        Some(NodeProgress::NotStarted(Skipped::EarlierRunFailed)) => UnitCheck::OtherFailed,
        Some(NodeProgress::Stopped) if dry.outcome == Outcome::Failed => UnitCheck::OtherFailed,
        Some(_) | None => UnitCheck::NotAsked,
    }
}
