use std::rc::Rc;
use std::sync::Arc;

use super::{FleetModel, Phase};
use crate::hub::fleet::{FleetMsg, FleetNodes, Reload};
use crate::hub::{Hub, fleet};
use crate::models::config::SavedConfig;
use crate::models::relay::Relay;

impl FleetModel {
    pub fn new(hub: Arc<Hub>, relay: Arc<Relay>, config: Rc<SavedConfig>) -> Self {
        hub.set_fleet_settings(config.read(|config| config.fleet.clone()));

        Self {
            hub,
            relay,
            config,
            ..Self::default()
        }
    }

    pub(super) fn start_reload(&mut self) {
        if !self.available() || self.loading() {
            return;
        }

        // The comparison reads the hive as it was. It counts as running until its end arrives.
        self.comparing.cancel();

        self.phase = Phase::Loading;
        fleet::reload_fleet(&self.hub);
        self.state_changed();
    }

    /// A load of the same flake shows the last rows and their status until the hive is read
    /// again. Running work belongs to the old load, whose answers never arrive. Only an install
    /// still reports its end.
    fn keep_rows(&mut self) {
        *self = Self {
            hub: Arc::clone(&self.hub),
            config: Rc::clone(&self.config),
            relay: Arc::clone(&self.relay),
            phase: Phase::Loading,
            version: core::mem::take(&mut self.version),
            flake_dir: core::mem::take(&mut self.flake_dir),
            nodes: core::mem::take(&mut self.nodes),
            local_host: self.local_host.take(),
            checked: core::mem::take(&mut self.checked),
            flake: core::mem::take(&mut self.flake),
            last_check: self.last_check,
            records: core::mem::take(&mut self.records),
            health: core::mem::take(&mut self.health),
            unrecorded: core::mem::take(&mut self.unrecorded),
            bootstrap: core::mem::take(&mut self.bootstrap),
            ..Self::default()
        };
    }

    fn forget(&mut self, phase: Phase) {
        *self = Self {
            hub: Arc::clone(&self.hub),
            config: Rc::clone(&self.config),
            relay: Arc::clone(&self.relay),
            phase,
            ..Self::default()
        };
    }

    pub(super) fn handle(&mut self, message: FleetMsg) {
        match message {
            FleetMsg::Reset(Reload::SameFlake) if self.available() => self.keep_rows(),
            FleetMsg::Reset(_) => self.forget(Phase::Unknown),
            FleetMsg::Absent => self.forget(Phase::Absent),
            FleetMsg::Detected => {
                self.phase = Phase::Loading;
                self.problem = "";
                self.message.clear();
            }
            FleetMsg::Ready(FleetNodes {
                nodes,
                local_host,
                version,
                flake,
            }) => {
                self.flake_dir = flake;
                self.phase = Phase::Ready;
                self.nodes = nodes;
                self.local_host = local_host;
                self.version = version;
                self.expected.clear();
                self.verdicts.clear();
            }
            FleetMsg::Failed(problem) => {
                self.phase = Phase::Failed;
                self.problem = problem.kind();
                self.message = problem.to_string();
                self.nodes.clear();
                self.checked.clear();
                self.checking_nodes.clear();
                self.expected.clear();
                self.verdicts.clear();
            }
            FleetMsg::Checking(names) => {
                self.checking_nodes = names.into_iter().collect();
            }
            FleetMsg::Status(found) => self.take_status(found),
            FleetMsg::Systems(found) => self.take_systems(found),
            FleetMsg::Compared(reply) => {
                if let Some(found) = self.comparing.answer(reply) {
                    self.take_systems(found);
                }
            }
            FleetMsg::Progress(states) => self.take_progress(states),
            FleetMsg::Deployed(outcome) => self.take_deployed(outcome),
            FleetMsg::ReviewProgress(states) => self.take_review_progress(states),
            FleetMsg::Reviewed(found) => self.take_reviewed(found),
            FleetMsg::Records(records) => self.take_records(records),
            FleetMsg::Health(report) => self.take_health(report),
            FleetMsg::RolledBack { node, result } => self.take_rolled_back(node, &result),
            FleetMsg::Log(read) => self.take_log(read),
            FleetMsg::Bootstrapped(ended) => self.take_bootstrapped(ended),
            FleetMsg::Upkeep(states) => self.take_upkeep(states),
            FleetMsg::UpkeepEnded(outcome) => self.take_upkeep_ended(outcome),
        }
    }
}
