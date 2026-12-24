use core::fmt;
use std::path::{Path, PathBuf};

use drakeflake_config::Nix;
use drakeflake_flake::{Host, SystemKind};
use drakeflake_render::HostName;
use serde_json::{Value, json};

use super::SystemModel;
use super::home::HomeCheck;
use crate::hub::{CacheUse, Capabilities, HubError, InputsMsg, LoadRequest, SetupMsg, TargetInfo};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
enum TargetStatus {
    #[default]
    Loading,
    Ready {
        kind: SystemKind,
        managed_path: Option<PathBuf>,
    },
    Failed(String),
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TargetState {
    flake: String,
    host: Option<HostName>,
    hosts: Vec<Host>,
    managed_setting: Option<String>,
    status: TargetStatus,
}

#[derive(Debug)]
pub enum TargetError {
    NoFlake,
    Host(drakeflake_flake::FlakeError),
    Managed(drakeflake_file::FileError),
}

impl From<&Nix> for TargetState {
    fn from(nix: &Nix) -> Self {
        Self {
            flake: nix.flake_path.clone(),
            host: nix.host.clone(),
            managed_setting: nix.managed_path.clone(),
            ..Self::default()
        }
    }
}

impl fmt::Display for TargetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoFlake => f.write_str("The flake path is empty."),
            Self::Host(error) => error.fmt(f),
            Self::Managed(error) => error.fmt(f),
        }
    }
}

/// `Display` shows the inner message, so the inner cause comes next in the chain.
impl core::error::Error for TargetError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NoFlake => None,
            Self::Host(error) => error.source(),
            Self::Managed(error) => error.source(),
        }
    }
}

impl TargetState {
    #[must_use = "the flake is only read"]
    pub fn flake(&self) -> &str {
        &self.flake
    }

    #[must_use = "the host is only read"]
    pub const fn host(&self) -> Option<&HostName> {
        self.host.as_ref()
    }

    #[must_use = "the setting is only read"]
    pub fn managed_setting(&self) -> Option<&str> {
        self.managed_setting.as_deref()
    }

    #[must_use = "the hosts are only read"]
    pub fn hosts(&self) -> &[Host] {
        &self.hosts
    }

    #[must_use = "the path is only read"]
    pub fn managed_path(&self) -> Option<&Path> {
        match &self.status {
            TargetStatus::Ready {
                managed_path,
                kind: _,
            } => managed_path.as_deref(),
            TargetStatus::Loading | TargetStatus::Failed(_) => None,
        }
    }

    #[must_use = "the error is only read"]
    pub fn error(&self) -> Option<&str> {
        match &self.status {
            TargetStatus::Failed(error) => Some(error),
            TargetStatus::Loading
            | TargetStatus::Ready {
                kind: _,
                managed_path: _,
            } => None,
        }
    }

    #[must_use = "the status is only read"]
    pub const fn is_ready(&self) -> bool {
        matches!(
            self.status,
            TargetStatus::Ready {
                kind: _,
                managed_path: _,
            }
        )
    }

    #[must_use = "the kind is only read"]
    pub const fn kind(&self) -> Option<SystemKind> {
        match self.status {
            TargetStatus::Ready {
                kind,
                managed_path: _,
            } => Some(kind),
            TargetStatus::Loading | TargetStatus::Failed(_) => None,
        }
    }

    #[must_use = "the JSON is only built"]
    pub fn hosts_json(&self) -> Value {
        self.hosts
            .iter()
            .map(|host| json!({ "name": host.name, "kind": host.kind.as_str() }))
            .collect()
    }

    #[must_use = "the capabilities are only read"]
    pub fn capabilities(&self) -> Capabilities {
        Capabilities::here(self.kind().unwrap_or_else(SystemKind::native))
    }

    fn host_setting(&self) -> Option<String> {
        self.host.as_ref().map(|host| host.as_str().to_owned())
    }
}

impl SystemModel {
    pub(super) fn load_configured(&self) {
        log::info!(
            "loading {}#{:?} (managed file setting {:?})",
            self.target.flake,
            self.target.host,
            self.target.managed_setting
        );
        self.load(CacheUse::Reuse);
    }

    pub(super) fn load(&self, cache: CacheUse) {
        self.hub.start(LoadRequest {
            flake: self.target.flake.clone(),
            preferred_host: self.target.host_setting(),
            managed_setting: self.target.managed_setting.clone(),
            cache_use: cache,
        });
    }

    pub(super) fn reload_target(&mut self, cache: CacheUse) {
        log::info!(
            "reloading {}#{:?} (cache: {cache:?})",
            self.target.flake,
            self.target.host
        );

        // A failed target keeps its error shown until the reload answers.
        if self.target.is_ready() {
            self.target.status = TargetStatus::Loading;
        }

        self.home_check = HomeCheck::Unknown;
        self.load(cache);
    }

    /// A running operation reads the target again at its end, so it must still be the same one.
    pub(super) fn choose_target(&mut self, flake: &str, host: &str, managed: &str) -> String {
        if self.hub.is_busy() {
            let reason = HubError::Busy.to_string();
            self.hub.log_warn(reason.as_str());
            return reason;
        }

        self.try_switch(flake, host, managed)
    }

    fn switch_target(&mut self, flake: &str, host: &str, managed: &str) -> Result<(), TargetError> {
        check_target(flake, host, managed)?;

        log::info!("target changed: flake {flake}, host {host:?}, managed file {managed:?}");
        self.hub.mail().setup.post(SetupMsg::TargetChanged);
        let host = non_empty(host).map(HostName::from);
        let managed = non_empty(managed);

        if self.target.is_ready() && flake == self.target.flake && host == self.target.host {
            self.target.managed_setting = managed;
            self.save_target();
            self.hub.set_managed(
                self.target.managed_setting.clone(),
                self.target.hosts.clone(),
            );
            return Ok(());
        }

        self.set_flake(flake.to_owned());
        self.set_host(host);
        self.target.managed_setting = managed;
        self.target.status = TargetStatus::Loading;
        self.home_check = HomeCheck::Unknown;
        self.run.forget();
        self.save_target();
        self.load(CacheUse::Reuse);
        Ok(())
    }

    /// The reason when the target is refused.
    fn try_switch(&mut self, flake: &str, host: &str, managed: &str) -> String {
        self.switch_target(flake, host, managed)
            .map_err(|error| error.to_string())
            .inspect_err(|reason| self.hub.log_warn(reason.as_str()))
            .err()
            .unwrap_or_default()
    }

    pub(super) fn load_selected(&mut self) {
        let Nix {
            flake_path,
            host,
            managed_path,
        } = self
            .config
            .read(|config| config.targets.active().nix.clone());

        self.try_switch(
            flake_path.trim(),
            host.as_ref().map_or("", HostName::as_str),
            managed_path.as_deref().unwrap_or_default(),
        );
    }

    pub(super) fn on_target(&mut self, info: TargetInfo) {
        let corrected = info.flake != self.target.flake;
        self.set_flake(info.flake);
        self.target.hosts = info.hosts;
        log::info!(
            "system loaded: {}#{} ({} hosts), managed file {:?}",
            self.target.flake,
            info.host,
            self.target.hosts.len(),
            info.managed_path
        );
        self.set_host(Some(info.host).filter(|host| !host.as_str().is_empty()));
        self.target.status = TargetStatus::Ready {
            kind: info.kind,
            managed_path: info.managed_path,
        };

        // A corrected override path stays out of the saved settings.
        if corrected && self.config.overrides().flake.is_none() {
            log::info!("flake path corrected to {}", self.target.flake);
            self.save_target();
        }
    }

    pub(super) fn on_target_error(&mut self, flake: String, hosts: Vec<Host>, error: String) {
        log::debug!("target error shown for {flake} ({} hosts)", hosts.len());
        self.set_flake(flake);
        self.target.hosts = hosts;
        self.target.status = TargetStatus::Failed(error);
    }

    fn set_flake(&mut self, flake: String) {
        if flake != self.target.flake {
            self.hub.mail().inputs.post(InputsMsg::Flake(flake.clone()));
        }

        self.target.flake = flake;
    }

    fn set_host(&mut self, host: Option<HostName>) {
        if host != self.target.host {
            self.hub.mail().inputs.post(InputsMsg::Host);
        }

        self.target.host = host;
    }

    fn save_target(&self) {
        let nix = Nix {
            flake_path: self.target.flake.clone(),
            host: self.target.host.clone(),
            managed_path: self.target.managed_setting.clone(),
        };

        self.config
            .update(|config| config.targets.set_active_nix(nix));
    }
}

fn non_empty(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_owned())
}

pub fn check_target(flake: &str, host: &str, managed: &str) -> Result<(), TargetError> {
    if flake.is_empty() {
        return Err(TargetError::NoFlake);
    }

    if !host.is_empty() {
        drakeflake_flake::validate_host(host).map_err(TargetError::Host)?;
    }

    if !managed.is_empty() {
        drakeflake_file::resolve_managed_path(
            None,
            Some(managed),
            drakeflake_config::LayoutMode::Single,
        )
        .map_err(TargetError::Managed)?;
    }

    Ok(())
}
