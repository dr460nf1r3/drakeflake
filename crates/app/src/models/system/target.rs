use std::path::{Path, PathBuf};

use drakeflake_config::Nix;
use drakeflake_flake::{Host, SystemKind};
use drakeflake_render::HostName;
use serde_json::{Value, json};

use super::SystemModel;
use super::check::{TargetError, check_target};
use super::home::HomeCheck;
use crate::hub::{
    CacheUse, Capabilities, HomePlace, HubError, InputsMsg, LoadRequest, SetupMsg, TargetInfo,
    load, target,
};

#[derive(Debug, Default, Clone, PartialEq, Eq)]
enum TargetStatus {
    #[default]
    Loading,
    Ready {
        kind: SystemKind,
        managed_path: Option<PathBuf>,
        place: HomePlace,
    },
    Failed(String),
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TargetState {
    flake: String,
    host: Option<HostName>,
    /// The kind the host has to have. `None` takes the first with its name.
    wanted_kind: Option<SystemKind>,
    hosts: Vec<Host>,
    managed_setting: Option<String>,
    status: TargetStatus,
}

impl From<&Nix> for TargetState {
    fn from(nix: &Nix) -> Self {
        Self {
            flake: nix.flake_path.clone(),
            host: nix.host.clone(),
            wanted_kind: kind_of(nix),
            managed_setting: nix.managed_path.clone(),
            ..Self::default()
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
                place: _,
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
                place: _,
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
                place: _,
            }
        )
    }

    #[must_use = "the kind is only read"]
    pub const fn kind(&self) -> Option<SystemKind> {
        match self.status {
            TargetStatus::Ready {
                kind,
                managed_path: _,
                place: _,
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
    pub const fn capabilities(&self) -> Capabilities {
        match self.status {
            TargetStatus::Ready {
                kind,
                place,
                managed_path: _,
            } => Capabilities::at(kind, place),
            TargetStatus::Loading | TargetStatus::Failed(_) => {
                Capabilities::here(SystemKind::native())
            }
        }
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
        load::start(
            &self.hub,
            LoadRequest {
                flake: self.target.flake.clone(),
                preferred_host: self.target.host_setting(),
                preferred_kind: self.target.wanted_kind,
                managed_setting: self.target.managed_setting.clone(),
                cache_use: cache,
            },
        );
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
    /// `kind` is empty when only the name was typed.
    pub(super) fn choose_target(
        &mut self,
        flake: &str,
        host: &str,
        managed: &str,
        kind: &str,
    ) -> String {
        if self.hub.is_busy() {
            let reason = HubError::Busy.to_string();
            self.hub.log_warn(reason.as_str());
            return reason;
        }

        self.try_switch(flake, host, managed, SystemKind::from_name(kind))
    }

    fn switch_target(
        &mut self,
        flake: &str,
        host: &str,
        managed: &str,
        kind: Option<SystemKind>,
    ) -> Result<(), TargetError> {
        check_target(flake, host, managed)?;

        log::info!("target changed: flake {flake}, host {host:?}, managed file {managed:?}");
        let host = non_empty(host).map(HostName::from);
        let managed = non_empty(managed);

        // The import check is about the generated file.
        if managed != self.target.managed_setting {
            self.hub.mail().setup.post(SetupMsg::Reset);
        }

        let same_name = flake == self.target.flake && host == self.target.host;
        let kind = kind
            .or_else(|| self.target.wanted_kind.filter(|_| same_name))
            .filter(|_| host.is_some());

        let same_kind = kind.is_none_or(|kind| self.target.kind() == Some(kind));

        if self.target.is_ready() && same_name && same_kind {
            self.target.managed_setting = managed;
            self.save_target();
            target::set_managed(
                &self.hub,
                self.target.managed_setting.clone(),
                self.target.hosts.clone(),
            );
            return Ok(());
        }

        self.set_flake(flake.to_owned());
        self.set_host(host, kind);
        self.target.managed_setting = managed;
        self.target.status = TargetStatus::Loading;
        self.home_check = HomeCheck::Unknown;
        self.run.forget();
        self.save_target();
        self.load(CacheUse::Reuse);
        Ok(())
    }

    /// The reason when the target is refused.
    fn try_switch(
        &mut self,
        flake: &str,
        host: &str,
        managed: &str,
        kind: Option<SystemKind>,
    ) -> String {
        self.switch_target(flake, host, managed, kind)
            .map_err(|error| error.to_string())
            .inspect_err(|reason| self.hub.log_warn(reason.as_str()))
            .err()
            .unwrap_or_default()
    }

    pub(super) fn load_selected(&mut self) {
        let nix = self
            .config
            .read(|config| config.targets.active().nix.clone());

        self.try_switch(
            nix.flake_path.trim(),
            nix.host.as_ref().map_or("", HostName::as_str),
            nix.managed_path.as_deref().unwrap_or_default(),
            kind_of(&nix),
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

        // Without a list of the hosts the kind is only a guess.
        let known = self.target.hosts.contains(&Host {
            name: info.host.clone(),
            kind: info.kind,
        });

        self.set_host(
            Some(info.host).filter(|host| !host.as_str().is_empty()),
            known.then_some(info.kind).or(self.target.wanted_kind),
        );
        self.target.status = TargetStatus::Ready {
            kind: info.kind,
            managed_path: info.managed_path,
            place: info.home_place,
        };

        // A corrected override path stays out of the saved settings.
        if corrected && self.config.overrides().flake.is_none() {
            log::info!("flake path corrected to {}", self.target.flake);
            self.save_target();
        } else {
            self.save_kind();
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

    fn set_host(&mut self, host: Option<HostName>, kind: Option<SystemKind>) {
        let other_kind =
            kind.is_some_and(|kind| self.target.wanted_kind.is_some_and(|old| old != kind));

        if other_kind || host != self.target.host {
            self.hub.mail().inputs.post(InputsMsg::Host);
        }

        self.target.host = host;
        self.target.wanted_kind = kind;
    }

    /// A target that was typed or saved by an older version has only a name.
    fn save_kind(&self) {
        let saved = self
            .config
            .read(|config| config.targets.active().nix.clone());

        let is_loaded = saved.flake_path == self.target.flake && saved.host == self.target.host;

        if is_loaded
            && saved.host.is_some()
            && saved.kind.is_none()
            && self.target.wanted_kind.is_some()
        {
            self.save_target();
        }
    }

    fn save_target(&self) {
        let nix = Nix {
            flake_path: self.target.flake.clone(),
            host: self.target.host.clone(),
            kind: self
                .target
                .wanted_kind
                .filter(|_| self.target.host.is_some())
                .map(|kind| kind.as_str().to_owned()),
            managed_path: self.target.managed_setting.clone(),
        };

        self.config
            .update(|config| config.targets.set_active_nix(nix));
    }
}

fn non_empty(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_owned())
}

fn kind_of(nix: &Nix) -> Option<SystemKind> {
    nix.kind.as_deref().and_then(SystemKind::from_name)
}
