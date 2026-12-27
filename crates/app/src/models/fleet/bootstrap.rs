//! The bootstrap sheet: the options it opens with for one node of this flake, the command it
//! shows, and the run it starts. Options are remembered per flake folder and node.

#[cfg(test)]
mod tests;

use drakeflake_config::NodeBootstrap;
use drakeflake_fleet::{
    Bootstrap, BootstrapOptions, BootstrapTarget, DEFAULT_SSH_PORT, Node, NodeName, PerRun,
    bootstrap_args,
};
use serde::Deserialize as _;
use serde_json::{Value, json};

use super::deploy::{command_line, outcome_word};
use super::remembered::{changed, overlay};
use super::settings::{whole_numbers, without_remembered};
use super::{FleetModel, Phase};
use crate::hub::fleet::{BootstrapEnd, BootstrapRequest, Bootstrapped};
use crate::hub::{Outcome, fleet};
use crate::models::relay::SystemNote;

const PROGRAM: &str = "nixos-anywhere";

static MISSING: Value = Value::Null;

/// What the bootstrap sheet sends: the node, where to log in, the options and the paths of this run.
#[derive(Debug, Clone, Copy)]
pub struct BootstrapSheet<'a> {
    pub node: &'a str,
    pub target: &'a Value,
    pub options: &'a Value,
    pub run: &'a Value,
}

/// The bootstrap that runs, or the one that ran last.
#[derive(Debug, Default)]
pub(super) struct LastBootstrap {
    node: String,
    running: bool,
    /// Empty while it runs. `not_started` when nixos-anywhere never ran.
    result: &'static str,
    /// Why nixos-anywhere never ran. Empty for every other result.
    detail: String,
    /// disko began to format the disks.
    wiped: bool,
    hardware: String,
}

/// The checked parts of a sheet, ready for the argv.
struct SheetValues {
    name: NodeName,
    target: BootstrapTarget,
    options: BootstrapOptions,
    run: PerRun,
}

/// Reads `{node, target, options, run}`. A missing part is `null`. Missing options and paths
/// read as the defaults, and a missing target is refused.
impl<'a> From<&'a Value> for BootstrapSheet<'a> {
    fn from(sheet: &'a Value) -> Self {
        let part = |key: &str| sheet.get(key).unwrap_or(&MISSING);

        Self {
            node: sheet
                .get("node")
                .and_then(Value::as_str)
                .unwrap_or_default(),
            target: part("target"),
            options: part("options"),
            run: part("run"),
        }
    }
}

impl BootstrapSheet<'_> {
    fn options(&self) -> Result<BootstrapOptions, String> {
        Option::<BootstrapOptions>::deserialize(&whole_numbers(self.options))
            .map_err(|error| format!("These bootstrap options cannot be used: {error}."))
            .map(Option::unwrap_or_default)
    }
}

impl FleetModel {
    pub(super) const fn bootstrap_running(&self) -> bool {
        self.bootstrap.running
    }

    fn hive_node(&self, name: &str) -> Option<&Node> {
        self.nodes.iter().find(|node| node.name == name)
    }

    /// The options `[fleet.bootstrap]` sets for every flake, as the sheet's JSON.
    fn bootstrap_defaults(&self) -> Value {
        self.config
            .read(|config| without_remembered(&config.fleet.bootstrap))
    }

    fn remembered_bootstrap(&self, name: &str) -> NodeBootstrap {
        self.config.read(|config| {
            config
                .fleet
                .bootstrap
                .nodes
                .get(&self.flake_dir)
                .and_then(|nodes| nodes.get(name))
                .cloned()
                .unwrap_or_default()
        })
    }

    /// What the sheet opens with for `name`: the target from the hive, the disks that will be
    /// wiped, and the options this flake remembers for the node on top of the defaults.
    pub(super) fn bootstrap_sheet_json(&self, name: &str) -> Value {
        let Some(node) = self.hive_node(name) else {
            return json!({});
        };

        let defaults = self.bootstrap_defaults();
        let remembered = self.remembered_bootstrap(name);
        let mut options = defaults.clone();
        overlay(
            &mut options,
            &serde_json::to_value(&remembered).unwrap_or_default(),
        );

        if let Value::Object(fields) = &mut options {
            fields.remove("hardware_path");
        }

        json!({
            "node": node.name,
            "host": node.target_host.clone().unwrap_or_default(),
            "user": "root",
            "port": node.target_port.unwrap_or(DEFAULT_SSH_PORT),
            "disks": node.disks,
            "this_machine": node.is_this_machine(self.local_host.as_deref()),
            "flake": self.flake_dir,
            "options": options,
            "defaults": defaults,
            "hardware_path": remembered.hardware_path.unwrap_or_default(),
        })
    }

    fn check_sheet(&self, sheet: &BootstrapSheet<'_>) -> Result<SheetValues, String> {
        let node = self
            .hive_node(sheet.node)
            .ok_or_else(|| format!("There is no node {} in the hive.", sheet.node))?;

        if node.is_this_machine(self.local_host.as_deref()) {
            return Err(format!(
                "{} is this machine. DrakeFlake never installs over the system it runs on.",
                node.name
            ));
        }

        let name: NodeName = node
            .name
            .parse()
            .map_err(|_refused| format!("{} cannot be installed.", node.name))?;

        let login = whole_numbers(sheet.target);
        let text = |key: &str| login.get(key).and_then(Value::as_str).unwrap_or_default();
        let port = login
            .get("port")
            .and_then(Value::as_u64)
            .and_then(|port| u16::try_from(port).ok())
            .unwrap_or_default();

        let target = BootstrapTarget::new(text("host"), text("user"), port).map_err(|_refused| {
            "The host, user or port cannot be passed to ssh safely. A host has letters, digits, dots, dashes, colons and brackets. A user starts with a lowercase letter.".to_owned()
        })?
        .with_forwarded_port(login.get("forwarded") == Some(&Value::Bool(true)));

        let options = sheet.options()?;
        let run = Option::<PerRun>::deserialize(sheet.run)
            .map_err(|error| format!("These paths or options cannot be used: {error}."))?
            .unwrap_or_default();

        Ok(SheetValues {
            name,
            target,
            options,
            run,
        })
    }

    fn args_of(&self, checked: &SheetValues) -> Result<Vec<String>, String> {
        bootstrap_args(&Bootstrap {
            flake_dir: self.flake_dir.as_ref(),
            node: &checked.name,
            target: &checked.target,
            options: &checked.options,
            run: &checked.run,
        })
        .map_err(|refusal| refusal.to_string())
    }

    /// A sheet whose argv can be built, so nothing that the run would refuse is saved.
    fn runnable(&self, sheet: &BootstrapSheet<'_>) -> Result<SheetValues, String> {
        let checked = self.check_sheet(sheet)?;
        self.args_of(&checked)?;
        Ok(checked)
    }

    /// The command the sheet shows read-only, or why the sheet cannot run.
    pub(super) fn bootstrap_plan_json(&self, sheet: &BootstrapSheet<'_>) -> Value {
        let found = self
            .check_sheet(sheet)
            .and_then(|checked| Ok((self.args_of(&checked)?, checked.options.wipes_disks())));

        let (command, wipes, error) = match found {
            Ok((args, wipes)) => (command_line(PROGRAM, &args), wipes, String::new()),
            Err(error) => (String::new(), false, error),
        };

        json!({
            "command": command,
            "wipes": wipes,
            "error": error,
            "unsaved": self.hub.unsaved_changes(),
        })
    }

    /// Returns why nothing started, or an empty text. `typed` must be the node name.
    pub(super) fn start_bootstrap(&mut self, sheet: &BootstrapSheet<'_>, typed: &str) -> String {
        if self.bootstrap.running || self.deploying || self.rollback_running() {
            return "Another fleet operation is still running.".to_owned();
        }

        // Rows kept over a reload can name nodes the flake no longer has.
        if self.phase != Phase::Ready {
            return "The hive is being read. Install once the node list is ready.".to_owned();
        }

        if typed != sheet.node {
            return format!("Type {} to confirm.", sheet.node);
        }

        let checked = match self.runnable(sheet) {
            Ok(checked) => checked,
            Err(refusal) => return refusal,
        };

        let Some(node) = self.hive_node(sheet.node).cloned() else {
            return format!("There is no node {} in the hive.", sheet.node);
        };

        self.save_bootstrap(sheet.node, &checked.options, &checked.run.hardware_path);

        let request = BootstrapRequest {
            node,
            local_host: self.local_host.clone(),
            target: checked.target,
            options: checked.options,
            run: checked.run,
        };

        match fleet::bootstrap(&self.hub, request) {
            Ok(()) => {
                self.forget_results();
                self.bootstrap = LastBootstrap {
                    node: sheet.node.to_owned(),
                    running: true,
                    ..LastBootstrap::default()
                };
                self.state_changed();
                String::new()
            }
            Err(error) => error.to_string(),
        }
    }

    /// Saves the options of the sheet without a run, as when it is closed after a change. The
    /// target and the other paths are not saved, so they can still be incomplete.
    pub(super) fn remember_bootstrap_sheet(&self, sheet: &BootstrapSheet<'_>) -> String {
        self.save_sheet(sheet).err().unwrap_or_default()
    }

    fn save_sheet(&self, sheet: &BootstrapSheet<'_>) -> Result<(), String> {
        self.hive_node(sheet.node)
            .ok_or_else(|| format!("There is no node {} in the hive.", sheet.node))?;

        let options = sheet.options()?;
        let path = sheet.run.get("hardware_path").and_then(Value::as_str);
        let run = PerRun {
            hardware_path: path.unwrap_or_default().to_owned(),
            ..PerRun::default()
        };

        options
            .check(self.flake_dir.as_ref(), &run)
            .map_err(|refusal| refusal.to_string())?;

        self.save_bootstrap(sheet.node, &options, &run.hardware_path);
        Ok(())
    }

    /// Only what differs from `[fleet.bootstrap]` is saved, under this flake folder and node.
    fn save_bootstrap(&self, name: &str, options: &BootstrapOptions, hardware_path: &str) {
        if self.flake_dir.is_empty() {
            return;
        }

        let options = serde_json::to_value(options).unwrap_or_default();
        let own = NodeBootstrap::deserialize(&changed(&options, &self.bootstrap_defaults()))
            .map(|own| NodeBootstrap {
                hardware_path: Some(hardware_path.to_owned()).filter(|path| !path.is_empty()),
                ..own
            })
            .inspect_err(|error| log::warn!("not remembering the bootstrap options: {error}"))
            .unwrap_or_default();

        log::info!(
            "remembering the bootstrap options of {name} in {}",
            self.flake_dir
        );

        self.config.update(|config| {
            let nodes = &mut config.fleet.bootstrap.nodes;
            let saved = nodes.entry(self.flake_dir.clone()).or_default();

            if own == NodeBootstrap::default() {
                saved.remove(name);
            } else {
                saved.insert(name.to_owned(), own);
            }

            if saved.is_empty() {
                nodes.remove(&self.flake_dir);
            }
        });
    }

    pub(super) fn take_bootstrapped(&mut self, ended: Bootstrapped) {
        if ended.flake != self.flake_dir {
            log::info!("the install of {} belongs to another flake", ended.node);
            return;
        }

        let (result, hardware, detail, wiped) = match ended.end {
            BootstrapEnd::NotStarted(why) => ("not_started", None, why, false),
            BootstrapEnd::Ran {
                outcome,
                wiped,
                replaced,
                hardware,
            } => {
                if replaced {
                    self.forget_old_system(&ended.node);
                }

                // A stopped install leaves the installer or an empty disk behind, not what the row knows.
                if outcome != Outcome::Succeeded {
                    self.checked.remove(&ended.node);
                }

                (outcome_word(outcome), hardware, String::new(), wiped)
            }
        };

        // The new hardware config is part of the flake now, so the options are read again.
        if hardware.is_some() {
            self.relay.system.post(SystemNote::Reload);
        }

        self.bootstrap = LastBootstrap {
            node: ended.node,
            running: false,
            result,
            detail,
            wiped,
            hardware: hardware
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default(),
        };
    }

    pub(super) fn bootstrap_json(&self) -> Value {
        json!({
            "node": self.bootstrap.node,
            "running": self.bootstrap.running,
            "result": self.bootstrap.result,
            "detail": self.bootstrap.detail,
            "wiped": self.bootstrap.wiped,
            "hardware": self.bootstrap.hardware,
        })
    }
}
