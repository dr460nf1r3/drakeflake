use core::str::FromStr;

use drakeflake_config::{
    Enabled, FleetBootstrap, FleetDeploy, FleetNumber, ProgramSource, StatusRefresh,
};
use drakeflake_fleet::{BootstrapOptions, Choice, DeployOptions};
use serde::Deserialize as _;
use serde_json::{Value, json};

use super::FleetModel;

impl FleetModel {
    fn edit_settings(&mut self, edit: impl FnOnce(&mut drakeflake_config::Fleet)) {
        self.config.update(|config| edit(&mut config.fleet));
        self.hub
            .set_fleet_settings(self.config.read(|config| config.fleet.clone()));
        self.state_changed();
    }

    pub(super) fn settings_json(&self) -> Value {
        self.config.read(|config| {
            let fleet = &config.fleet;

            json!({
                "status_refresh": fleet.status_refresh.as_str(),
                "status_minutes": fleet.clamped(FleetNumber::StatusMinutes),
                "status_timeout": fleet.clamped(FleetNumber::StatusTimeout),
                "health_timeout": fleet.clamped(FleetNumber::HealthTimeout),
                "log_lines": fleet.clamped(FleetNumber::LogLines),
                "colmena_source": fleet.colmena_source.as_str(),
                "nixos_anywhere_source": fleet.nixos_anywhere_source.as_str(),
                "flake": self.flake_dir,
                "tray_checks": fleet.tray_checks,
                "deploy": without_remembered(&fleet.deploy),
                "bootstrap": without_remembered(&fleet.bootstrap),
            })
        })
    }

    /// Sets one enum setting by its word. `what` names it in the log and the refusal.
    fn store_choice<T>(
        &mut self,
        what: &str,
        name: &str,
        set: impl FnOnce(&mut drakeflake_config::Fleet, T),
    ) -> String
    where
        T: FromStr,
    {
        let Ok(choice) = name.parse::<T>() else {
            log::warn!("ignoring unknown {what} {name:?}");
            return format!("Unknown {what} \"{name}\"");
        };

        log::info!("{what} set to {name}");
        self.edit_settings(|fleet| set(fleet, choice));
        String::new()
    }

    pub(super) fn store_status_refresh(&mut self, name: &str) -> String {
        self.store_choice("refresh", name, |fleet, refresh: StatusRefresh| {
            fleet.status_refresh = refresh;
        })
    }

    pub(super) fn store_colmena_source(&mut self, name: &str) -> String {
        self.store_choice("colmena source", name, |fleet, source: ProgramSource| {
            fleet.colmena_source = source;
        })
    }

    pub(super) fn store_nixos_anywhere_source(&mut self, name: &str) -> String {
        self.store_choice(
            "nixos-anywhere source",
            name,
            |fleet, source: ProgramSource| fleet.nixos_anywhere_source = source,
        )
    }

    /// Only the loaded hive can be added, since the tray finds a hive through the app's last
    /// read of it. Any folder can be removed.
    pub(super) fn store_tray_checks(&mut self, folder: &str, enabled: Enabled) -> String {
        let loaded = !folder.is_empty() && folder == self.flake_dir;

        if enabled == Enabled::On && !loaded {
            log::warn!("not adding {folder:?} to the tray checks: it is not the loaded hive");
            return "Only the loaded hive can be checked by the tray.".to_owned();
        }

        log::info!("tray checks for {folder}: {enabled:?}");
        self.edit_settings(|fleet| fleet.set_tray_checks(folder, enabled));
        String::new()
    }

    pub(super) fn store_number(&mut self, name: &str, value: i32) -> String {
        let Ok(number) = name.parse::<FleetNumber>() else {
            log::warn!("ignoring unknown fleet setting {name:?}");
            return format!("Unknown setting \"{name}\"");
        };

        let mut fleet = self.config.read(|config| config.fleet.clone());
        let set = u32::try_from(value)
            .map_err(|_negative| format!("{} cannot be negative", number.key()))
            .and_then(|value| {
                fleet
                    .set_number(number, value)
                    .map_err(|error| error.to_string())
            });

        match set {
            Ok(()) => {
                log::info!("fleet setting {name} = {value}");
                self.edit_settings(|saved| *saved = fleet);
                String::new()
            }
            Err(refusal) => {
                log::warn!("ignoring fleet setting {name} = {value}: {refusal}");
                self.state_changed();
                refusal
            }
        }
    }

    /// The fleet crate checks the options as a deploy would, so a saved default always deploys.
    pub(super) fn store_deploy_defaults(&mut self, options: &Value) -> String {
        let options = whole_numbers(options);
        let checked = DeployOptions::deserialize(&options)
            .and_then(|_| FleetDeploy::deserialize(&options))
            .map_err(|error| deploy_option_refusal(&error));

        self.store_defaults("deploy", checked, |fleet, deploy| {
            fleet.deploy = FleetDeploy {
                flakes: core::mem::take(&mut fleet.deploy.flakes),
                nodes: core::mem::take(&mut fleet.deploy.nodes),
                ..deploy
            };
        })
    }

    /// As the deploy defaults, checked as a bootstrap reads them. The options of nodes stay.
    pub(super) fn store_bootstrap_defaults(&mut self, options: &Value) -> String {
        let options = whole_numbers(options);
        let checked = BootstrapOptions::deserialize(&options)
            .and_then(|_| FleetBootstrap::deserialize(&options))
            .map_err(|error| format!("These bootstrap options cannot be used: {error}."));

        self.store_defaults("bootstrap", checked, |fleet, bootstrap| {
            fleet.bootstrap = FleetBootstrap {
                nodes: core::mem::take(&mut fleet.bootstrap.nodes),
                ..bootstrap
            };
        })
    }

    fn store_defaults<T>(
        &mut self,
        what: &str,
        checked: Result<T, String>,
        set: impl FnOnce(&mut drakeflake_config::Fleet, T),
    ) -> String {
        match checked {
            Ok(table) => {
                log::info!("fleet {what} defaults changed");
                self.edit_settings(|fleet| set(fleet, table));
                String::new()
            }
            Err(refusal) => {
                log::warn!("ignoring fleet {what} defaults: {refusal}");
                self.state_changed();
                refusal
            }
        }
    }
}

/// The defaults the sheets and the Settings section edit. The options remembered per flake and per
/// node are only shown in the sheets, and a deploy rejects them as unknown options.
pub fn without_remembered(table: &impl serde::Serialize) -> Value {
    let mut value = serde_json::to_value(table).unwrap_or_default();

    if let Value::Object(fields) = &mut value {
        fields.remove("flakes");
        fields.remove("nodes");
    }

    value
}

/// qtbridge turns every QML number into a float, and serde refuses `10.0` for a `u32`. A float with
/// a fraction stays a float, so the refusal names it.
pub fn whole_numbers(value: &Value) -> Value {
    match value {
        Value::Number(number) => number
            .as_f64()
            .filter(|float| {
                float.fract() == 0.0_f64 && (0.0_f64..=f64::from(u32::MAX)).contains(float)
            })
            .and_then(|float| format!("{float:.0}").parse::<u64>().ok())
            .map_or_else(|| value.clone(), Value::from),
        Value::Array(items) => items.iter().map(whole_numbers).collect(),
        Value::Object(fields) => fields
            .iter()
            .map(|(key, field)| (key.clone(), whole_numbers(field)))
            .collect(),
        Value::Null | Value::Bool(_) | Value::String(_) => value.clone(),
    }
}

/// What `change` changes besides in the deploy options, and whether they only upload keys then.
pub fn deploy_rules(options: &Value, change: &Value) -> Value {
    let read = |value: &Value| Choice::deserialize(value).unwrap_or_default();
    let (before, change) = (read(options), read(change));
    let implied = before.implied_by(change);
    let goal = implied.goal.or(change.goal).or(before.goal);

    json!({
        "implied": implied,
        "keys_only": goal.unwrap_or_default().keys_only(),
    })
}

pub fn deploy_option_refusal(error: &serde_json::Error) -> String {
    format!(
        "These deploy options cannot be used: {error}. A Nix option name may hold only letters, digits and dashes, and a value must not start with a dash."
    )
}

#[cfg(test)]
mod tests;
