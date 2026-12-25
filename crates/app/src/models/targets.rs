use std::rc::Rc;
use std::sync::Arc;

use drakeflake_config::{Direction, Enabled, Nix, Targets, TargetsError};
use drakeflake_open::{OpenRequest, Section};
use qtbridge::qobject;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::hub::{Hub, HubError};
use crate::models::config::SavedConfig;
use crate::models::relay::{OpenNote, Relay, SystemNote};
use crate::models::system::check_target;
use crate::raise::raise_window;

/// The saved flakes. Loading one is the work of the system model.
#[derive(Default)]
pub struct TargetsModel {
    hub: Arc<Hub>,
    relay: Arc<Relay>,
    config: Rc<SavedConfig>,
}

#[derive(Deserialize)]
struct Fields {
    name: String,
    flake: String,
    host: String,
    managed: String,
}

impl Fields {
    fn read(fields: &Value) -> Result<(String, Nix), HubError> {
        let Self {
            name,
            flake,
            host,
            managed,
        } = Self::deserialize(fields).map_err(|error| HubError::invalid(error.to_string()))?;

        let (flake, host, managed) = (flake.trim(), host.trim(), managed.trim());
        check_target(flake, host, managed).map_err(|error| HubError::invalid(error.to_string()))?;

        let nix = Nix {
            flake_path: flake.to_owned(),
            host: (!host.is_empty()).then(|| host.into()),
            kind: None,
            managed_path: (!managed.is_empty()).then(|| managed.to_owned()),
        };

        Ok((name, nix))
    }
}

impl TargetsModel {
    pub const fn new(hub: Arc<Hub>, relay: Arc<Relay>, config: Rc<SavedConfig>) -> Self {
        Self { hub, relay, config }
    }

    fn edit_list<T>(
        &self,
        edit: impl FnOnce(&mut Targets) -> Result<T, TargetsError>,
    ) -> Result<T, HubError> {
        let mut targets = self.config.read(|config| config.targets.clone());
        let done = edit(&mut targets).map_err(|error| HubError::invalid(error.to_string()))?;
        self.config.update(|config| config.targets = targets);

        Ok(done)
    }

    fn load_active(&self) {
        self.relay.system.post(SystemNote::TargetSelected);
    }

    fn try_switch(&self, name: &str) -> Result<(), HubError> {
        if self.hub.is_busy() {
            return Err(HubError::Busy);
        }

        self.config.read(|config| {
            config.targets.find(name).map_or(Ok(()), |target| {
                let Nix {
                    flake_path,
                    host,
                    kind: _,
                    managed_path,
                } = &target.nix;

                check_target(
                    flake_path.trim(),
                    host.as_ref().map_or("", |host| host.as_str()),
                    managed_path.as_deref().unwrap_or_default(),
                )
                .map_err(|error| HubError::invalid(error.to_string()))
            })
        })?;

        self.edit_list(|targets| targets.select(name))?;
        log::info!("switching to the target {name:?}");
        self.load_active();
        Ok(())
    }

    fn try_edit(&self, old: &str, fields: &Value) -> Result<(), HubError> {
        let (name, mut nix) = Fields::read(fields)?;

        // The page shows only the name of the host, which is still the same one.
        nix.kind = self.config.read(|config| {
            let saved = &config.targets.find(old)?.nix;
            let same = (&saved.flake_path, &saved.host) == (&nix.flake_path, &nix.host);
            saved.kind.clone().filter(|_| same)
        });

        let reload = self.config.read(|config| {
            let active = config.targets.active();
            active.name.as_str() == old && active.nix != nix
        });

        if reload && self.hub.is_busy() {
            return Err(HubError::Busy);
        }

        self.edit_list(|targets| targets.edit(old, &name, nix))?;

        if reload {
            self.load_active();
        }

        Ok(())
    }

    fn try_remove(&self, name: &str) -> Result<(), HubError> {
        let removed = self.edit_list(|targets| targets.remove(name))?.nix;
        let shared = self.config.read(|config| {
            config.targets.iter().any(|kept| {
                (&kept.nix.flake_path, &kept.nix.host) == (&removed.flake_path, &removed.host)
            })
        });

        if !shared {
            self.hub.forget_cache(removed);
        }

        Ok(())
    }
}

#[qobject]
impl TargetsModel {
    qproperty!("targets", Read = targets, Notify = state_changed);
    qproperty!("active", Read = active, Notify = state_changed);

    pub fn targets(&self) -> Value {
        self.config.read(|config| {
            config
                .targets
                .iter()
                .map(|target| {
                    json!({
                        "name": target.name,
                        "flake": target.nix.flake_path,
                        "host": target.nix.host.as_ref().map_or("", |host| host.as_str()),
                        "managed": target.nix.managed_path.as_deref().unwrap_or_default(),
                        "tray": target.tray,
                        "active": config.targets.is_active(target),
                    })
                })
                .collect()
        })
    }

    pub fn active(&self) -> String {
        self.config
            .read(|config| config.targets.active().name.as_str().to_owned())
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qsignal]
    fn open_requested(&mut self, section: String, target: String);

    /// Empty for the running system without a specialisation.
    #[qsignal]
    fn specialisation_requested(&mut self, name: String);

    /// The user is empty for an option of the system.
    #[qsignal]
    fn option_requested(&mut self, name: String, user: String);

    #[qsignal]
    fn package_requested(&mut self, attr: String);

    #[qslot]
    pub fn drain(&mut self) {
        for note in self.relay.open.take() {
            let mut request = match note {
                OpenNote::AtStart(request) => request,
                OpenNote::FromTray(mut request) => {
                    raise_window(request.token.take());
                    request
                }
            };

            if let Some(name) = request.specialisation.take() {
                self.specialisation_requested(name);
                continue;
            }

            if let Some(option) = request.option.take() {
                let user = request.home_user.take().unwrap_or_default();
                self.option_requested(option.as_str().to_owned(), user);
                continue;
            }

            if let Some(package) = request.package.take() {
                self.package_requested(package.as_str().to_owned());
                continue;
            }

            if let Some((section, target)) = self.wanted(request) {
                self.open_requested(section, target);
            }
        }

        if !self.hub.mail().targets.take().is_empty() {
            self.state_changed();
        }
    }

    #[qslot]
    pub fn suggest_name(&self, flake: String) -> String {
        self.config
            .read(|config| config.targets.free_name(flake.trim()).as_str().to_owned())
    }

    #[qslot]
    pub fn switch_to(&self, name: String) -> String {
        reason(self.try_switch(&name))
    }

    #[qslot]
    pub fn add(&self, fields: Value) -> String {
        reason(
            Fields::read(&fields)
                .and_then(|(name, nix)| self.edit_list(|targets| targets.add(&name, nix))),
        )
    }

    #[qslot]
    pub fn edit(&self, old: String, fields: Value) -> String {
        reason(self.try_edit(&old, &fields))
    }

    #[qslot]
    pub fn remove(&self, name: String) -> String {
        reason(self.try_remove(&name))
    }

    #[qslot]
    pub fn move_up(&self, name: String) -> String {
        self.move_one(&name, Direction::Up)
    }

    #[qslot]
    pub fn move_down(&self, name: String) -> String {
        self.move_one(&name, Direction::Down)
    }

    #[qslot]
    pub fn set_tray(&self, name: String, enabled: bool) -> String {
        reason(self.edit_list(|targets| targets.set_tray(&name, Enabled::from(enabled))))
    }
}

impl TargetsModel {
    /// The page and the target to show, each empty when it stays. `None` for a target that is not saved.
    fn wanted(&self, request: OpenRequest) -> Option<(String, String)> {
        let target = request.target.unwrap_or_default();
        let known = self
            .config
            .read(|config| target.is_empty() || config.targets.find(&target).is_some());

        if !known {
            log::warn!("a request for the unknown target {target:?} is ignored");
            return None;
        }

        let section = request.section.map_or("", Section::as_str).to_owned();
        Some((section, target))
    }

    fn move_one(&self, name: &str, direction: Direction) -> String {
        reason(self.edit_list(|targets| {
            targets.move_one(name, direction);
            Ok(())
        }))
    }
}

/// Empty when it worked, as every slot reports to QML.
fn reason(result: Result<(), HubError>) -> String {
    result
        .err()
        .map(|error| error.to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
