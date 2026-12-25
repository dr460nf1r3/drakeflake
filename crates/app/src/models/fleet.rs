#[cfg(test)]
mod tests;

mod bootstrap;
mod compare;
mod deploy;
mod handle;
mod phase;
mod remembered;
mod remote;
mod review;
mod rollback;
mod rows;
mod settings;
mod sort;
mod status;
mod upkeep;

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use drakeflake_config::Enabled;
use drakeflake_exec::CancelToken;
use drakeflake_fleet::{Goal, Health, Node, Verdict};
use qtbridge::qobject;
use serde_json::Value;

use self::bootstrap::{BootstrapSheet, LastBootstrap};
use self::compare::Asked;
use self::deploy::Sheet;
use self::phase::{Checked, Phase};
use self::remote::{LastTerminal, ShownLog};
use self::review::ShownReview;
pub(super) use self::review::{changes_json, finding_json};
use self::rollback::LastRollback;
use self::upkeep::LastUpkeep;
use crate::hub::Hub;
use crate::hub::fleet::{FlakeRevisions, NodeRecords, NodeStates, Systems, UnitList};
use crate::models::config::SavedConfig;
use crate::models::relay::Relay;
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct FleetModel {
    hub: Arc<Hub>,
    relay: Arc<Relay>,
    config: Rc<SavedConfig>,
    phase: Phase,
    problem: &'static str,
    message: String,
    version: String,
    /// The flake folder the build locations of its nodes are remembered for.
    flake_dir: String,
    nodes: Vec<Node>,
    local_host: Option<String>,
    checked: BTreeMap<String, Checked>,
    flake: FlakeRevisions,
    checking: bool,
    /// The nodes the running check reads, so a check of one node marks only its row.
    checking_nodes: BTreeSet<String>,
    status_message: String,
    last_check: Option<i64>,
    expected: Systems,
    verdicts: BTreeMap<String, Verdict>,
    comparing: Option<CancelToken>,
    compare_message: String,
    asked: Asked,
    progress: NodeStates,
    /// What the last deploy was asked to do with each node.
    goals: BTreeMap<String, Goal>,
    deploying: bool,
    /// `succeeded`, `failed` or `cancelled` after a deploy, else empty.
    deploy_result: &'static str,
    records: NodeRecords,
    health: BTreeMap<String, Health>,
    unrecorded: BTreeSet<String>,
    rollback: LastRollback,
    log: ShownLog,
    terminal: LastTerminal,
    review: ShownReview,
    bootstrap: LastBootstrap,
    upkeep: LastUpkeep,
}

#[qobject]
impl FleetModel {
    qproperty!("available", Read = available, Notify = state_changed);
    qproperty!("loading", Read = loading, Notify = state_changed);
    qproperty!("problem", Read = problem, Notify = state_changed);
    qproperty!("message", Read = message, Notify = state_changed);
    qproperty!("version", Read = version, Notify = state_changed);
    qproperty!("nodes", Read = nodes, Notify = state_changed);
    qproperty!("tags", Read = tags, Notify = state_changed);
    qproperty!("checking", Read = checking, Notify = state_changed);
    qproperty!("comparing", Read = comparing, Notify = state_changed);
    qproperty!(
        "compare_message",
        Read = compare_message,
        Notify = state_changed
    );
    qproperty!(
        "status_message",
        Read = status_message,
        Notify = state_changed
    );
    qproperty!(
        "attention_count",
        Read = attention_count,
        Notify = state_changed
    );
    qproperty!("settings", Read = settings, Notify = state_changed);
    qproperty!("deploying", Read = deploying, Notify = state_changed);
    qproperty!(
        "deploy_result",
        Read = deploy_result,
        Notify = state_changed
    );
    qproperty!("rollback", Read = rollback, Notify = state_changed);
    qproperty!("log", Read = log, Notify = state_changed);
    qproperty!("terminal", Read = terminal, Notify = state_changed);
    qproperty!("review", Read = review, Notify = state_changed);
    qproperty!("bootstrap", Read = bootstrap, Notify = state_changed);
    qproperty!("upkeep", Read = upkeep, Notify = state_changed);

    pub const fn available(&self) -> bool {
        !matches!(self.phase, Phase::Unknown | Phase::Absent)
    }

    pub const fn loading(&self) -> bool {
        matches!(self.phase, Phase::Unknown | Phase::Loading)
    }

    pub fn problem(&self) -> String {
        self.problem.to_owned()
    }

    pub fn message(&self) -> String {
        self.message.clone()
    }

    pub fn version(&self) -> String {
        self.version.clone()
    }

    pub fn nodes(&self) -> Value {
        Value::Array(self.nodes.iter().map(|node| self.row(node)).collect())
    }

    pub fn tags(&self) -> Value {
        self.tag_list()
    }

    pub const fn checking(&self) -> bool {
        self.checking
    }

    pub fn status_message(&self) -> String {
        self.status_message.clone()
    }

    pub const fn comparing(&self) -> bool {
        self.comparing.is_some()
    }

    pub fn compare_message(&self) -> String {
        self.compare_message.clone()
    }

    pub fn attention_count(&self) -> i32 {
        self.attention()
    }

    pub fn settings(&self) -> Value {
        self.settings_json()
    }

    pub const fn deploying(&self) -> bool {
        self.deploying
    }

    pub fn deploy_result(&self) -> String {
        self.deploy_result.to_owned()
    }

    pub fn rollback(&self) -> Value {
        self.rollback_json()
    }

    pub fn log(&self) -> Value {
        self.log_json()
    }

    pub fn terminal(&self) -> Value {
        self.terminal_json()
    }

    pub fn review(&self) -> Value {
        self.review_json()
    }

    pub fn bootstrap(&self) -> Value {
        self.bootstrap_json()
    }

    pub fn upkeep(&self) -> Value {
        self.upkeep_json()
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().fleet.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    #[qslot]
    pub fn reload(&mut self) {
        self.start_reload();
    }

    /// Evaluates the system of every node. Only this slot and a deploy after it start a comparison.
    #[qslot]
    pub fn compare(&mut self) -> String {
        self.start_compare()
    }

    #[qslot]
    pub fn cancel_compare(&self) {
        if let Some(token) = &self.comparing {
            log::info!("cancelling the fleet comparison");
            token.cancel();
        }
    }

    /// Returns why nothing started, or an empty text. A running check or operation is no reason.
    #[qslot]
    pub fn check_all(&mut self) -> String {
        self.check_every_node()
    }

    #[qslot]
    pub fn check_node(&mut self, name: String) -> String {
        self.check_named(&name)
    }

    /// Whether the last check is older than the interval, so opening the page should check at once.
    #[qslot]
    pub fn check_due(&self) -> bool {
        self.is_check_due()
    }

    #[qslot]
    pub fn set_status_refresh(&mut self, name: String) -> String {
        self.store_status_refresh(&name)
    }

    /// Turns the tray's check of the hive in `folder` on or off. Returns why it did not change.
    #[qslot]
    pub fn set_tray_checks(&mut self, folder: String, on: bool) -> String {
        self.store_tray_checks(&folder, Enabled::from(on))
    }

    #[qslot]
    pub fn set_colmena_source(&mut self, name: String) -> String {
        self.store_colmena_source(&name)
    }

    #[qslot]
    pub fn set_nixos_anywhere_source(&mut self, name: String) -> String {
        self.store_nixos_anywhere_source(&name)
    }

    #[qslot]
    pub fn set_bootstrap_defaults(&mut self, options: Value) -> String {
        self.store_bootstrap_defaults(&options)
    }

    #[qslot]
    pub fn set_fleet_number(&mut self, name: String, value: i32) -> String {
        self.store_number(&name, value)
    }

    #[qslot]
    pub fn set_deploy_defaults(&mut self, options: Value) -> String {
        self.store_deploy_defaults(&options)
    }

    /// The run-wide options the deploy sheet opens with for the loaded flake.
    #[qslot]
    pub fn deploy_defaults(&self) -> Value {
        self.flake_defaults()
    }

    #[qslot]
    #[expect(clippy::unused_self, reason = "qtbridge slots are methods")]
    pub fn deploy_rules(&self, options: Value, change: Value) -> Value {
        settings::deploy_rules(&options, &change)
    }

    /// What a deploy of `names` would run. `nodes` holds, by name, the options the sheet changed.
    #[qslot]
    pub fn deploy_plan(&self, names: Value, options: Value, nodes: Value) -> Value {
        self.plan_json(&Sheet::new(&names, &options, &nodes))
    }

    #[qslot]
    pub fn deploy(&mut self, names: Value, options: Value, nodes: Value) -> String {
        self.start_deploy(&Sheet::new(&names, &options, &nodes))
    }

    #[qslot]
    pub fn dismiss_results(&mut self) {
        self.forget_results();
        self.state_changed();
    }

    /// Builds the nodes of the sheet and compares each built system with the running one. With
    /// `units` it copies the systems to the nodes and asks which units change.
    #[qslot]
    pub fn review_deploy(
        &mut self,
        names: Value,
        options: Value,
        nodes: Value,
        units: bool,
    ) -> String {
        let units = if units { UnitList::Ask } else { UnitList::Skip };
        self.start_review(&Sheet::new(&names, &options, &nodes), units)
    }

    #[qslot]
    pub fn cancel_review(&self) {
        self.cancel_running_review();
    }

    #[qslot]
    pub fn clear_review(&mut self) {
        self.drop_review();
    }

    /// Saves the options of the sheet for the loaded flake without a deploy.
    #[qslot]
    pub fn remember_deploy(&self, names: Value, options: Value, nodes: Value) -> String {
        self.remember_sheet(&Sheet::new(&names, &options, &nodes))
    }

    /// Only from the confirm button of the roll back sheet, with the system it showed.
    #[qslot]
    pub fn roll_back(&mut self, name: String, target: String) -> String {
        self.start_roll_back(&name, &target)
    }

    /// `chore` is `collect`, where `number` is the days to keep, or `restart`, where it is the
    /// nodes that restart at once.
    #[qslot]
    pub fn maintain(&mut self, names: Value, chore: String, number: i32) -> String {
        self.start_upkeep(&names, &chore, number)
    }

    /// Reads the last `log_lines` journal lines of `unit` on `node` into `log`.
    #[qslot]
    pub fn show_log(&mut self, node: String, unit: String) -> String {
        self.start_log(&node, &unit)
    }

    /// Opens a terminal with an ssh login to `node`. Returns why it did not open, or an empty text.
    #[qslot]
    pub fn open_terminal(&mut self, node: String) -> String {
        self.start_terminal(&node)
    }

    /// The target, disks and options the bootstrap sheet of `node` opens with.
    #[qslot]
    pub fn bootstrap_sheet(&self, node: String) -> Value {
        self.bootstrap_sheet_json(&node)
    }

    /// `sheet` is `{node, target, options, run}` as the bootstrap sheet holds it.
    #[qslot]
    pub fn bootstrap_plan(&self, sheet: Value) -> Value {
        self.bootstrap_plan_json(&BootstrapSheet::from(&sheet))
    }

    /// Only from the Install button. `typed` is what the user typed to confirm the node name.
    #[qslot]
    pub fn bootstrap_node(&mut self, sheet: Value, typed: String) -> String {
        self.start_bootstrap(&BootstrapSheet::from(&sheet), &typed)
    }

    #[qslot]
    pub fn remember_bootstrap(&self, sheet: Value) -> String {
        self.remember_bootstrap_sheet(&BootstrapSheet::from(&sheet))
    }
}
