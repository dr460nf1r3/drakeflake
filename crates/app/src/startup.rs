#[cfg(test)]
mod tests;

use core::str::FromStr;

use drakeflake_config::{Config, Nix};
use drakeflake_open::{
    HOME_USER_VAR, OPTION_VAR, OpenRequest, PACKAGE_VAR, SECTION_VAR, SPECIALISATION_VAR,
    TARGET_VAR,
};
use drakeflake_render::HostName;

const FLAKE_VAR: &str = "DRAKEFLAKE_FLAKE";
const HOST_VAR: &str = "DRAKEFLAKE_HOST";
const MANAGED_VAR: &str = "DRAKEFLAKE_MANAGED_FILE";
const SETUP_VAR: &str = "DRAKEFLAKE_SETUP";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launch {
    Setup,
    Load,
}

#[derive(Debug, Clone)]
pub struct Startup {
    config: Config,
    overrides: Overrides,
    launch: Launch,
    opens: OpenRequest,
    warning: Option<String>,
}

/// Values from the environment that win over the saved settings for this run only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overrides {
    pub flake: Option<String>,
    pub host: Option<HostName>,
    pub managed: Option<String>,
}

impl Overrides {
    pub fn from_env() -> Self {
        Self::from_lookup(variable)
    }

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Self {
        let value = |name: &str| {
            let value = lookup(name).filter(|value| !is_blank(value))?;
            log::info!("{name}={value} overrides the saved settings");
            Some(value)
        };

        Self {
            flake: value(FLAKE_VAR),
            host: value(HOST_VAR).map(HostName::from),
            managed: value(MANAGED_VAR),
        }
    }

    #[must_use = "the effective target is only built"]
    pub fn apply(&self, saved: &Nix) -> Nix {
        Nix {
            flake_path: self
                .flake
                .clone()
                .unwrap_or_else(|| saved.flake_path.clone()),
            host: self
                .host
                .clone()
                .or_else(|| saved.host.clone())
                .filter(|host| !is_blank(host.as_str())),
            // Another flake or host has its own kind.
            kind: saved
                .kind
                .clone()
                .filter(|_| self.flake.is_none() && self.host.is_none()),
            managed_path: self
                .managed
                .clone()
                .or_else(|| saved.managed_path.clone().filter(|value| !is_blank(value))),
        }
    }
}

impl Startup {
    pub const fn config(&self) -> &Config {
        &self.config
    }

    pub const fn launch(&self) -> Launch {
        self.launch
    }

    /// What to open instead of the Overview.
    pub fn opens(&self) -> Option<OpenRequest> {
        (self.opens != OpenRequest::default()).then(|| self.opens.clone())
    }

    /// Why the target named by the environment is not loaded.
    pub fn warning(&self) -> Option<&str> {
        self.warning.as_deref()
    }

    pub fn into_parts(self) -> (Config, Overrides) {
        (self.config, self.overrides)
    }

    pub fn from_env(mut config: Config) -> Self {
        if let Some(value) = std::env::var_os("DRAKEFLAKE_BLUR") {
            log::info!(
                "DRAKEFLAKE_BLUR={} overrides the saved settings",
                value.to_string_lossy()
            );
        }

        let warning = select_target(&mut config, variable(TARGET_VAR));
        let overrides = Overrides::from_env();
        let flake = overrides.apply(&config.targets.active().nix).flake_path;
        let launch = if needs_setup(&flake, &overrides) {
            Launch::Setup
        } else {
            Launch::Load
        };

        Self {
            config,
            overrides,
            launch,
            opens: OpenRequest {
                section: known(SECTION_VAR, variable(SECTION_VAR)),
                specialisation: variable(SPECIALISATION_VAR),
                option: known(OPTION_VAR, variable(OPTION_VAR)),
                package: known(PACKAGE_VAR, variable(PACKAGE_VAR)),
                home_user: variable(HOME_USER_VAR),
                ..OpenRequest::default()
            },
            warning,
        }
    }
}

fn variable(name: &str) -> Option<String> {
    match std::env::var(name) {
        Ok(value) => Some(value),
        Err(std::env::VarError::NotPresent) => None,
        Err(std::env::VarError::NotUnicode(_)) => {
            log::warn!("{name} is ignored because it is not UTF-8");
            None
        }
    }
}

/// It only picks a saved target, so the environment cannot add one.
fn select_target(config: &mut Config, wanted: Option<String>) -> Option<String> {
    let wanted = wanted.filter(|name| !is_blank(name))?;

    match config.targets.select(wanted.trim()) {
        Ok(()) => {
            log::info!("{TARGET_VAR}={wanted} picks the target");
            None
        }
        Err(error) => Some(format!("{TARGET_VAR} is ignored: {error}")),
    }
}

fn known<T>(name: &str, wanted: Option<String>) -> Option<T>
where
    T: FromStr<Err: core::fmt::Display>,
{
    let wanted = wanted.filter(|value| !is_blank(value))?;

    wanted
        .trim()
        .parse()
        .inspect_err(|error| log::warn!("{name} is ignored: {error}"))
        .ok()
}

fn is_blank(value: &str) -> bool {
    value.trim().is_empty()
}

fn needs_setup(flake: &str, overrides: &Overrides) -> bool {
    if std::env::var(SETUP_VAR).is_ok_and(|value| value == "1") {
        return true;
    }

    let first_start = !drakeflake_config::config_path().is_ok_and(|path| path.is_file())
        && overrides.flake.is_none();

    let has_flake = !is_blank(flake)
        && drakeflake_flake::local_flake_dir(flake)
            .is_some_and(|dir| dir.join("flake.nix").is_file());

    log::debug!("first start: {first_start}, flake at {flake}: {has_flake}");
    first_start && !has_flake
}
