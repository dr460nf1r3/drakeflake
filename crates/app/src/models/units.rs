mod opened;
mod rows;

#[cfg(test)]
mod tests;

use std::collections::BTreeSet;
use std::sync::Arc;

use drakeflake_units::{Action, Manager, Unit};
use opened::Opened;
use qtbridge::qobject;
use rows::{UnitRow, key_text, parse_key};
use serde_json::{Value, json};

use crate::hub::units::{self, Definitions, UnitKey, UnitsMsg};
use crate::hub::{Hub, Request};
use crate::models::vec_model::{handle_all, vec_list_model};

#[derive(Default)]
pub struct UnitsModel {
    hub: Arc<Hub>,
    /// `None` until systemd answered or for another host.
    units: Option<Vec<(Manager, Unit)>>,
    installed: Vec<UnitKey>,
    elsewhere: bool,
    /// `None` until the configuration was read.
    definitions: Option<Arc<Definitions>>,
    new_failures: BTreeSet<UnitKey>,
    query: String,
    with_all: bool,
    opened: Option<Opened>,
    rows: Vec<UnitRow>,
    revision: i32,
    /// What QML last read, so a look every few seconds that finds nothing new changes nothing.
    opened_value: Value,
    log_value: Value,
    listing: Request,
    defining: Request,
    watching: Request,
    tracing: Request,
}

vec_list_model!(UnitsModel, UnitRow, rows, notify = state_changed);

impl UnitsModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: UnitsMsg) {
        match message {
            UnitsMsg::Reset => {
                self.close_unit();
                self.listing.reset();
                self.defining.reset();
                self.units = None;
                self.installed.clear();
                self.elsewhere = false;
                self.definitions = None;
            }
            UnitsMsg::Listed(reply) => {
                if let Some(listing) = self.listing.answer(reply) {
                    self.elsewhere = !listing.here;
                    self.units = listing.here.then_some(listing.units);

                    if let Some(installed) = listing.installed {
                        self.installed = installed;
                    }

                    self.look_at_opened();
                }
            }
            UnitsMsg::Defined(reply) => {
                if let Some(definitions) = self.defining.answer(reply) {
                    self.definitions = Some(Arc::new(definitions));
                    self.trace();
                }
            }
            UnitsMsg::Watched(reply) => {
                if let Some(((), result)) = self.watching.settle(reply)
                    && let Some(opened) = &mut self.opened
                {
                    let is_first = opened.is_unread();
                    opened.take(result);

                    if is_first {
                        self.trace();
                    }
                }
            }
            UnitsMsg::Origin(reply) => {
                if let Some(((), Ok(origin))) = self.tracing.settle(reply)
                    && let Some(opened) = &mut self.opened
                {
                    opened.origin = Some(origin);
                }
            }
            UnitsMsg::NewFailures(failed) => self.new_failures = failed.into_iter().collect(),
        }
    }

    /// Another host has no state to ask about.
    fn look_at_opened(&mut self) {
        if self.elsewhere {
            self.trace();
            return;
        }

        if let Some(opened) = &self.opened
            && !self.watching.is_running()
        {
            let (key, log, cursor) = opened.question();
            self.watching
                .ask((), units::watch(&self.hub, key, log, cursor));
        }
    }

    /// Finds the settings behind the open unit, once the configuration and its file are known.
    fn trace(&mut self) {
        if let Some(definitions) = &self.definitions
            && let Some(opened) = &self.opened
            && (self.elsewhere || !opened.is_unread())
        {
            let ticket = units::find_origin(
                &self.hub,
                opened.key.clone(),
                Arc::clone(definitions),
                opened.fragment(),
            );

            self.tracing.ask((), ticket);
        }
    }

    fn close_unit(&mut self) {
        self.opened = None;
        self.watching.reset();
        self.tracing.reset();
    }

    fn publish(&mut self) {
        self.refresh();

        let opened = self
            .opened
            .as_ref()
            .map_or_else(|| json!({}), Opened::to_json);

        let log = self
            .opened
            .as_ref()
            .map_or_else(|| json!({}), Opened::log_json);

        if self.opened_value != opened {
            self.opened_value = opened;
            self.opened_changed();
        }

        if self.log_value != log {
            self.log_value = log;
            self.log_changed();
        }
    }
}

#[qobject(Base = QListModel)]
impl UnitsModel {
    qproperty!("loading", Read = loading, Notify = state_changed);
    qproperty!("here", Read = here, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!(
        "definitions_error",
        Read = definitions_error,
        Notify = state_changed
    );
    qproperty!("new_failures", Read = new_failures, Notify = state_changed);
    qproperty!("revision", Read = revision, Notify = state_changed);
    qproperty!("opened", Read = opened, Notify = opened_changed);
    qproperty!("log", Read = log, Notify = log_changed);

    pub const fn loading(&self) -> bool {
        self.units.is_none() && self.listing.is_running()
    }

    pub const fn here(&self) -> bool {
        !self.elsewhere
    }

    pub fn error(&self) -> String {
        self.listing.error()
    }

    pub fn definitions_error(&self) -> String {
        self.defining.error()
    }

    pub fn new_failures(&self) -> Value {
        self.new_failures
            .iter()
            .map(|key| {
                json!({
                    "key": key_text(key),
                    "unit": key.name.as_str(),
                    "of_user": key.manager == Manager::User,
                })
            })
            .collect()
    }

    pub const fn revision(&self) -> i32 {
        self.revision
    }

    pub fn opened(&self) -> Value {
        self.opened_value.clone()
    }

    pub fn log(&self) -> Value {
        self.log_value.clone()
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qsignal]
    fn opened_changed(&mut self);

    #[qsignal]
    fn log_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().units.take();

        if handle_all(self, messages, Self::handle) {
            self.publish();
        }
    }

    #[qslot]
    pub fn load(&mut self) {
        self.listing.ask((), units::list(&self.hub));

        if self.hub.target().is_some() {
            self.defining.ask((), units::define(&self.hub));
        }

        self.publish();
    }

    /// Only the state. The page calls it every few seconds.
    #[qslot]
    pub fn look_again(&mut self) {
        if self.units.is_some() && !self.listing.is_running() {
            self.listing.ask((), units::list_again(&self.hub));
        }
    }

    #[qslot]
    pub fn filter(&mut self, query: String, with_all: bool) {
        self.query = query.to_lowercase();
        self.with_all = with_all;
        self.publish();
    }

    #[qslot]
    pub fn open(&mut self, key: String) {
        self.close_unit();
        self.opened = parse_key(&key).map(Opened::new);
        self.look_at_opened();
        self.publish();
    }

    #[qslot]
    pub fn close(&mut self) {
        self.close_unit();
        self.publish();
    }

    #[qslot]
    pub fn show_log(&mut self) {
        if let Some(opened) = &mut self.opened {
            opened.want_log();
        }

        // The answer that is on its way has no log.
        self.watching.reset();
        self.look_at_opened();
        self.publish();
    }

    #[qslot]
    pub fn act(&self, action: String) {
        let Some(opened) = &self.opened else {
            return;
        };

        let started = action
            .parse::<Action>()
            .map_err(|error| error.to_string())
            .and_then(|action| {
                units::act(&self.hub, &opened.key, action).map_err(|error| error.to_string())
            });

        if let Err(error) = started {
            self.hub.log_warn(error);
        }
    }

    #[qslot]
    pub fn forget_new_failures(&mut self) {
        self.new_failures.clear();
        self.publish();
    }
}
