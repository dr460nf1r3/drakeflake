use core::fmt;
use std::collections::BTreeMap;
use std::sync::Arc;

use drakeflake_hardware::Cpu;
use drakeflake_pins::Module;
use drakeflake_render::PackageAttr;
use drakeflake_state::{Commit, Origin, Pin, PinnedPackage};
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::pins::{Checked, Found, Hardware, Pinned, PinsMsg, Update};
use crate::hub::{ChangesMsg, Hub, Request, Ticket, pins};
use crate::models::vec_model::handle_all;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    LookUp,
    Check,
    Update,
    Modules,
}

impl fmt::Display for Job {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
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
    /// Only the page that started a job shows its error.
    request: Request<Job>,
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

    fn start(&mut self, job: Job, ask: impl FnOnce(&Arc<Hub>) -> Ticket) {
        if !self.request.is_running() {
            self.current.clear();
            self.request.ask(job, ask(&self.hub));
        }
    }

    fn checked(&mut self, checked: Checked) {
        let mut problems = Vec::new();

        for (origin, result) in checked {
            match result {
                Ok(commit) => {
                    self.newest.insert(origin, commit);
                }
                Err(error) => problems.push(format!("{}: {error}", origin.label())),
            }
        }

        self.request.fail(Job::Check, &problems.join("\n"));
    }

    fn handle(&mut self, message: PinsMsg) {
        match message {
            PinsMsg::Reset => {
                self.request.reset();
                self.found = None;
                self.newest.clear();
                self.current.clear();
                self.hardware = None;
                self.modules = None;
            }
            PinsMsg::Found(reply) => {
                if let Some(found) = self.request.answer(reply) {
                    self.found = Some(found);
                }
            }
            PinsMsg::Checked(reply) => {
                if let Some(checked) = self.request.answer(reply) {
                    self.checked(checked);
                }
            }
            PinsMsg::Updated(reply) => {
                if let Some((origin, update)) = self.request.answer(reply) {
                    // The branch may have moved on since the check.
                    self.newest.remove(&origin);

                    if update == Update::Current {
                        self.current = origin.label();
                    }
                }
            }
            PinsMsg::Hardware(hardware) => {
                if self.hardware != hardware {
                    self.modules = None;
                    self.hardware = hardware;
                }
            }
            PinsMsg::Modules(reply) => {
                if let Some(modules) = self.request.answer(reply) {
                    self.modules = Some(modules);
                }
            }
        }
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
        name_of(self.request.job())
    }

    pub fn failed(&self) -> String {
        name_of(self.request.failed())
    }

    pub fn error(&self) -> String {
        self.request.error()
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
            (Err(error), _) => self.request.fail(Job::LookUp, &error),
            (Ok(_), Err(error)) => self.request.fail(Job::LookUp, &error),
            (Ok(_), Ok(origin)) => {
                let attr = PackageAttr::from(attr);
                self.start(Job::LookUp, |hub| pins::look_up(hub, attr, origin));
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
        if self.request.job() == Some(Job::LookUp) {
            self.request.cancel();
        }

        if self.request.failed() == Some(Job::LookUp) {
            self.request.clear_error();
        }

        self.found = None;
        self.state_changed();
    }

    #[qslot]
    pub fn cancel(&mut self) {
        self.request.cancel();
    }

    #[qslot]
    pub fn check(&mut self) {
        self.start(Job::Check, pins::check);
        self.state_changed();
    }

    #[qslot]
    pub fn update(&mut self, source: String) {
        match source.parse::<Origin>() {
            Ok(origin) => self.start(Job::Update, |hub| pins::update(hub, origin)),
            Err(error) => self.request.fail(Job::Check, &error),
        }

        self.state_changed();
    }

    #[qslot]
    pub fn load_hardware(&self) {
        pins::look_at_hardware(&self.hub);
    }

    #[qslot]
    pub fn find_modules(&mut self) {
        if let Some(hardware) = &self.hardware {
            let machine = hardware.machine.clone();
            self.start(Job::Modules, |hub| pins::find_modules(hub, machine));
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
        self.request.clear_error();
        self.current.clear();
        self.state_changed();
    }
}

fn name_of(job: Option<Job>) -> String {
    job.map_or_else(String::new, |job| job.to_string())
}

#[cfg(test)]
mod tests;
