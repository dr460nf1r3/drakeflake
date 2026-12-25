//! The deploy options the sheet remembers, per flake folder and per node of that flake. The
//! options travel as JSON in the shape of `DeployOptions`, so the layers merge key by key.

use drakeflake_config::{FlakeDeploy, NodeDeploy};
use drakeflake_fleet::{DeployOptions, NodeName, NodeOptions};
use serde::Deserialize as _;
use serde_json::{Map, Value, json};

use super::FleetModel;
use super::deploy::Sheet;
use super::settings::{deploy_option_refusal, whole_numbers, without_remembered};

/// The keys of the options colmena applies to each node on its own.
const PER_NODE: [&str; 7] = [
    "goal",
    "build_on_target",
    "upload_keys",
    "reboot",
    "substitute",
    "gzip",
    "force_replace_unknown_profiles",
];

impl FleetModel {
    /// The run-wide options the sheet opens with: the ones last used for this flake, falling back
    /// to the defaults of every flake key by key.
    pub(super) fn flake_defaults(&self) -> Value {
        self.config.read(|config| {
            let mut options = without_remembered(&config.fleet.deploy);

            if let Some(flake) = config.fleet.deploy.flakes.get(&self.flake_dir) {
                overlay(
                    &mut options,
                    &serde_json::to_value(flake).unwrap_or_default(),
                );
            }

            options
        })
    }

    /// The options of a node on top of `run_wide`. The nodes of `sheet` hold, by name, every per-node
    /// option the sheet sets for that node, which replace the remembered ones. A `null` there
    /// resets the node to the run-wide options.
    pub(super) fn node_options(
        &self,
        name: &str,
        run_wide: &Value,
        sheet: &Sheet<'_>,
    ) -> Result<NodeOptions, String> {
        let own = match sheet.nodes.get(name) {
            Some(Value::Null) => json!({}),
            Some(changed) => changed.clone(),
            None if sheet.is_next_boot() => without_activation(self.remembered_node(name)),
            None => self.remembered_node(name),
        };

        let mut effective = run_wide.clone();
        overlay(&mut effective, &per_node(&whole_numbers(&own)));

        DeployOptions::deserialize(&effective)
            .map(|options| NodeOptions::from(&options))
            .map_err(|error| deploy_option_refusal(&error))
    }

    /// One entry per node: its options, the ones that differ from the run-wide options, and
    /// whether its hive builds it on the node.
    pub(super) fn node_options_json(
        &self,
        nodes: &[(NodeName, NodeOptions)],
        run_wide: &DeployOptions,
    ) -> Value {
        let run_wide_json = per_node(&serde_json::to_value(run_wide).unwrap_or_default());

        nodes
            .iter()
            .map(|(name, options)| {
                let hive = self
                    .nodes
                    .iter()
                    .find(|node| node.name == name.as_str())
                    .is_some_and(|node| node.build_on_target);

                let effective =
                    per_node(&serde_json::to_value(options.over(run_wide)).unwrap_or_default());

                json!({
                    "name": name.as_str(),
                    "own": *options != NodeOptions::from(run_wide),
                    "changed": changed(&effective, &run_wide_json),
                    "options": effective,
                    "hive": hive,
                    "reboots": options.effective().reboot,
                    "keys_only": options.goal.keys_only(),
                })
            })
            .collect()
    }

    /// Saves the run-wide options as this flake's, and each node's options where they differ from
    /// them. Entries of other nodes stay, also of nodes the hive no longer has.
    pub(super) fn remember(&self, run_wide: &DeployOptions, nodes: &[(NodeName, NodeOptions)]) {
        if self.flake_dir.is_empty() {
            return;
        }

        let run_wide_json = serde_json::to_value(run_wide).unwrap_or_default();
        let defaults = self
            .config
            .read(|config| without_remembered(&config.fleet.deploy));

        let flake = FlakeDeploy::deserialize(&changed(&run_wide_json, &defaults))
            .inspect_err(|error| log::warn!("not remembering the run-wide deploy options: {error}"))
            .unwrap_or_default();

        let own: Vec<(&NodeName, NodeDeploy)> = nodes
            .iter()
            .map(|(name, options)| {
                let node = serde_json::to_value(options.over(run_wide)).unwrap_or_default();
                let own =
                    NodeDeploy::deserialize(&changed(&per_node(&node), &per_node(&run_wide_json)))
                        .unwrap_or_default();

                (name, own)
            })
            .collect();

        log::info!("remembering the deploy options of {}", self.flake_dir);

        self.config.update(|config| {
            let deploy = &mut config.fleet.deploy;

            if flake == FlakeDeploy::default() {
                deploy.flakes.remove(&self.flake_dir);
            } else {
                deploy.flakes.insert(self.flake_dir.clone(), flake);
            }

            let saved = deploy.nodes.entry(self.flake_dir.clone()).or_default();

            for (name, options) in own {
                if options.is_empty() {
                    saved.remove(name.as_str());
                } else {
                    saved.insert(name.as_str().to_owned(), options);
                }
            }

            if saved.is_empty() {
                deploy.nodes.remove(&self.flake_dir);
            }
        });
    }

    fn remembered_node(&self, name: &str) -> Value {
        self.config.read(|config| {
            config
                .fleet
                .deploy
                .nodes
                .get(&self.flake_dir)
                .and_then(|nodes| nodes.get(name))
                .and_then(|node| serde_json::to_value(node).ok())
                .unwrap_or_else(|| json!({}))
        })
    }
}

fn without_activation(mut own: Value) -> Value {
    if let Value::Object(fields) = &mut own {
        fields.remove("goal");
        fields.remove("reboot");
    }

    own
}

/// Sets every key of `top` that is not null on `base`.
pub(super) fn overlay(base: &mut Value, top: &Value) {
    if let (Value::Object(base), Value::Object(top)) = (base, top) {
        for (key, value) in top.iter().filter(|(_, value)| !value.is_null()) {
            base.insert(key.clone(), value.clone());
        }
    }
}

fn per_node(options: &Value) -> Value {
    let fields: Map<String, Value> = PER_NODE
        .iter()
        .filter_map(|key| Some(((*key).to_owned(), options.get(*key)?.clone())))
        .collect();

    Value::Object(fields)
}

/// The keys of `options` whose value differs from `base`.
pub(super) fn changed(options: &Value, base: &Value) -> Value {
    let fields: Map<String, Value> = options
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(key, value)| base.get(key.as_str()) != Some(*value))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();

    Value::Object(fields)
}

#[cfg(test)]
mod tests;
