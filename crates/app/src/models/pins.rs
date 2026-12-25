use core::fmt;
use std::collections::BTreeMap;
use std::sync::Arc;

use drakeflake_exec::CancelToken;
use drakeflake_pins::{Cpu, Module, PinsError};
use drakeflake_render::PackageAttr;
use drakeflake_state::{Commit, Origin, Pin, PinnedPackage};
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::pins::{Found, Hardware, Pinned, PinsMsg, Update};
use crate::hub::{ChangesMsg, Hub};
use crate::models::vec_model::handle_all;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Job {
    #[default]
    None,
    LookUp,
    Check,
    Update,
    Modules,
}

impl fmt::Display for Job {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::None => "",
            Self::LookUp => "look-up",
            Self::Check => "check",
            Self::Update => "update",
            Self::Modules => "modules",
        })
    }
}

/// Runs one job at a time.
#[derive(Default)]
pub struct PinsModel {
    hub: Arc<Hub>,
    job: Job,
    token: Option<CancelToken>,
    /// The job `error` belongs to, so only the page that started it shows it.
    failed: Job,
    error: String,
    found: Option<Found>,
    /// The newest commits of the last check.
    newest: BTreeMap<Origin, Commit>,
    /// The label of the source an update found nothing new for.
    current: String,
    hardware: Option<Hardware>,
    /// `None` until they were read once.
    modules: Option<(Pin, Vec<Module>)>,
}

impl PinsModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn start(&mut self, job: Job, begin: impl FnOnce(&Arc<Hub>) -> CancelToken) {
        if self.job == Job::None {
            self.error.clear();
            self.current.clear();
            self.token = Some(begin(&self.hub));
            self.job = job;
        }
    }

    fn end<T>(&mut self, result: Result<T, PinsError>) -> Option<T> {
        let failed = core::mem::take(&mut self.job);
        self.token = None;

        result
            .inspect_err(|error| {
                if !error.is_cancelled() {
                    log::warn!("{error}");
                    self.failed = failed;
                    self.error = error.to_string();
                }
            })
            .ok()
    }

    fn handle(&mut self, message: PinsMsg) {
        match message {
            PinsMsg::Found(result) => self.found = self.end(result),
            PinsMsg::Checked(checked) => {
                let mut problems = Vec::new();
                self.end(Ok(()));

                for (origin, result) in checked {
                    match result {
                        Ok(commit) => {
                            self.newest.insert(origin, commit);
                        }
                        Err(error) if error.is_cancelled() => {}
                        Err(error) => problems.push(format!("{}: {error}", origin.label())),
                    }
                }

                self.failed = Job::Check;
                self.error = problems.join("\n");
            }
            PinsMsg::Updated(origin, result) => {
                let update = self.end(result);

                // The branch may have moved on since the check.
                if update.is_some() {
                    self.newest.remove(&origin);
                }

                if update == Some(Update::Current) {
                    self.current = origin.label();
                }
            }
            PinsMsg::Hardware(hardware) => {
                if self.hardware != hardware {
                    self.modules = None;
                    self.hardware = hardware;
                }
            }
            PinsMsg::Modules(result) => self.modules = self.end(result),
        }
    }

    fn refuse(&mut self, job: Job, error: impl ToString) {
        self.failed = job;
        self.error = error.to_string();
    }
}

#[qobject]
impl PinsModel {
    qproperty!("job", Read = job, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("failed", Read = failed, Notify = state_changed);
    qproperty!("found", Read = found, Notify = state_changed);
    qproperty!("newest", Read = newest, Notify = state_changed);
    qproperty!("current", Read = current, Notify = state_changed);
    qproperty!("hardware", Read = hardware, Notify = state_changed);
    qproperty!("modules", Read = modules, Notify = state_changed);

    pub fn job(&self) -> String {
        self.job.to_string()
    }

    pub fn failed(&self) -> String {
        self.failed.to_string()
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub fn found(&self) -> Value {
        self.found.as_ref().map_or(Value::Null, |found| {
            json!({
                "attr": found.attr,
                "label": found.from.label(),
                "version": found.version,
                "rev": found.pin.rev,
                "date": found.pin.date,
            })
        })
    }

    pub fn newest(&self) -> Value {
        json!(self.newest)
    }

    pub fn current(&self) -> String {
        self.current.clone()
    }

    pub fn hardware(&self) -> Value {
        self.hardware.as_ref().map_or(Value::Null, |hardware| {
            json!({
                "name": format!("{} {}", hardware.machine.vendor, hardware.machine.model).trim(),
                "cpu": match hardware.machine.cpu {
                    Some(Cpu::Amd) => "amd",
                    Some(Cpu::Intel) => "intel",
                    None => "",
                },
                "wantsModule": hardware.wants_module,
            })
        })
    }

    pub fn modules(&self) -> Value {
        self.modules.as_ref().map_or(Value::Null, |(_, modules)| {
            modules.iter().map(|module| json!(module.name)).collect()
        })
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().pins.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    /// `source` is `pull:<number>`, `channel:<name>` or `revision:<commit>`.
    #[qslot]
    pub fn look_up(&mut self, attr: String, source: String) {
        self.found = None;
        let attr = attr.trim();
        let attr = attr.strip_prefix("pkgs.").unwrap_or(attr);

        match (
            drakeflake_validate::parse_package(attr),
            source.parse::<Origin>(),
        ) {
            (Err(error), _) => self.refuse(Job::LookUp, error),
            (Ok(_), Err(error)) => self.refuse(Job::LookUp, error),
            (Ok(_), Ok(origin)) => {
                let attr = PackageAttr::from(attr);
                self.start(Job::LookUp, |hub| hub.look_up_pinned(attr, origin));
            }
        }

        self.state_changed();
    }

    /// Stages the package that was found.
    #[qslot]
    pub fn take(&mut self, note: String) {
        if let Some(found) = self.found.take() {
            let package = PinnedPackage::new(found.from, &note);
            let change = Pinned::Package(found.attr, package, found.pin);
            self.hub.mail().changes.post(ChangesMsg::Pinned(change));
        }

        self.state_changed();
    }

    /// Drops the answer and the error of the dialog.
    #[qslot]
    pub fn forget(&mut self) {
        if self.job == Job::LookUp {
            self.cancel();
        }

        if self.failed == Job::LookUp {
            self.error.clear();
        }

        self.found = None;
        self.state_changed();
    }

    #[qslot]
    pub fn cancel(&self) {
        if let Some(token) = &self.token {
            token.cancel();
        }
    }

    #[qslot]
    pub fn check(&mut self) {
        self.start(Job::Check, Hub::check_pins);
        self.state_changed();
    }

    #[qslot]
    pub fn update(&mut self, source: String) {
        match source.parse::<Origin>() {
            Ok(origin) => self.start(Job::Update, |hub| hub.update_pin(origin)),
            Err(error) => self.refuse(Job::Check, error),
        }

        self.state_changed();
    }

    #[qslot]
    pub fn load_hardware(&self) {
        self.hub.look_at_hardware();
    }

    #[qslot]
    pub fn find_modules(&mut self) {
        if let Some(hardware) = &self.hardware {
            let machine = hardware.machine.clone();
            self.start(Job::Modules, |hub| hub.find_modules(machine));
        }

        self.state_changed();
    }

    /// Stages the import of a module from `modules`.
    #[qslot]
    pub fn use_module(&self, name: String) {
        let known = self.modules.iter().find_map(|(pin, modules)| {
            let module = modules.iter().find(|module| module.name == name)?;
            Some(Pinned::Module(module.path.clone(), pin.clone()))
        });

        if let Some(change) = known {
            self.hub.mail().changes.post(ChangesMsg::Pinned(change));
        }
    }

    #[qslot]
    pub fn dismiss(&mut self) {
        self.error.clear();
        self.current.clear();
        self.state_changed();
    }
}

#[cfg(test)]
mod tests;
