#[cfg(test)]
mod tests;

use drakeflake_config::{Config, Nix};
use drakeflake_open::{OpenRequest, SECTION_VAR, SPECIALISATION_VAR, Section, TARGET_VAR};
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
    section: Option<Section>,
    specialisation: Option<String>,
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
        (self.section.is_some() || self.specialisation.is_some()).then(|| OpenRequest {
            section: self.section,
            specialisation: self.specialisation.clone(),
            ..OpenRequest::default()
        })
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
            section: section(variable(SECTION_VAR)),
            specialisation: variable(SPECIALISATION_VAR),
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

fn section(wanted: Option<String>) -> Option<Section> {
    let wanted = wanted.filter(|name| !is_blank(name))?;

    wanted
        .trim()
        .parse()
        .inspect_err(|error| log::warn!("{SECTION_VAR} is ignored: {error}"))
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
