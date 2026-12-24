mod guided;
mod preview;

use std::collections::HashMap;
use std::sync::Arc;

use drakeflake_flake::lock::{LockedInput, UpdateCheck};
use guided::Guided;
use qtbridge::qobject;
use serde::Serialize;
use serde_json::{Value, json};

use crate::hub::guided::GuidedMsg;
use crate::hub::{Hub, HubError, InputsMsg, LockReadError, Mode, Outcome, Upstream};
use crate::models::relay::{Relay, SystemNote};
use crate::models::vec_model::handle_all;

#[derive(Serialize)]
struct InputRow<'a> {
    #[serde(flatten)]
    input: &'a LockedInput,
    #[serde(skip_serializing_if = "Option::is_none")]
    check: Option<&'a UpdateCheck>,
}

#[derive(Default)]
pub struct InputsModel {
    hub: Arc<Hub>,
    relay: Arc<Relay>,
    flake: String,
    inputs: Vec<LockedInput>,
    checks: HashMap<String, UpdateCheck>,
    error: String,
    checking: bool,
    preview: Value,
    previewing: bool,
    guided: Guided,
}

impl InputsModel {
    pub fn new(hub: Arc<Hub>, relay: Arc<Relay>, flake: String) -> Self {
        Self {
            hub,
            relay,
            flake,
            ..Self::default()
        }
    }

    fn rows(&self) -> Vec<InputRow<'_>> {
        self.inputs
            .iter()
            .map(|input| InputRow {
                input,
                check: self.checks.get(&input.name),
            })
            .collect()
    }

    fn handle(&mut self, message: InputsMsg) {
        match message {
            InputsMsg::Flake(flake) => {
                self.checking = false;
                self.preview = Value::Null;
                self.previewing = false;
                self.guided = Guided::default();
                self.flake = flake;
            }
            InputsMsg::Lock(result) => self.on_lock(result),
            InputsMsg::Checks { flake, checks } if flake == self.flake => {
                self.checks = checks.into_iter().collect();
                self.checking = false;
                log::debug!("upstream checks of {} inputs done", self.checks.len());
            }
            InputsMsg::Checks { flake, checks: _ } => {
                log::debug!("dropping the upstream checks of {flake}: another flake is shown");
            }
            InputsMsg::Updated(outcome) => self.on_updated(outcome),
            InputsMsg::Preview(result) if self.previewing => {
                self.previewing = false;
                self.preview = preview::json_of(&result);
            }
            InputsMsg::Preview(_) => log::debug!("dropping the preview of another flake"),
            InputsMsg::Guided(message) => self.on_guided(message),
        }
    }

    fn on_lock(&mut self, result: Result<Vec<LockedInput>, LockReadError>) {
        match result {
            Ok(inputs) => {
                log::debug!("flake.lock read: {} inputs", inputs.len());
                self.inputs = inputs;
                self.error.clear();
            }
            Err(error) => {
                log::debug!("flake.lock error shown: {error}");
                self.inputs.clear();
                self.error = error.to_string();
                self.checking = false;
            }
        }

        self.checks.clear();
    }

    fn on_guided(&mut self, message: GuidedMsg) {
        let read_again = match &message {
            GuidedMsg::Ready(_) | GuidedMsg::Applied(_) | GuidedMsg::Stopped(_) => true,
            GuidedMsg::PutBack(outcome) => outcome.is_success(),
            GuidedMsg::At(_) | GuidedMsg::Locked(_) => false,
        };

        self.guided.handle(message);

        if read_again {
            self.checking = true;
            self.hub.load_lock(self.flake.clone(), Upstream::Check);
            self.relay.system.post(SystemNote::Reload);
        }
    }

    fn on_updated(&mut self, outcome: Outcome) {
        if !outcome.is_success() {
            log::debug!("flake.lock update failed. Keeping the old view");
            return;
        }

        self.hub
            .log("flake.lock updated. Rebuild to start using the new versions.");
        self.checking = true;
        self.hub.load_lock(self.flake.clone(), Upstream::Check);
        self.relay.system.post(SystemNote::Reload);
    }
}

#[qobject]
impl InputsModel {
    qproperty!("inputs", Read = inputs, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("checking", Read = checking, Notify = state_changed);
    qproperty!("preview", Read = preview, Notify = state_changed);
    qproperty!("previewing", Read = previewing, Notify = state_changed);
    qproperty!("guided", Read = guided, Notify = state_changed);

    pub fn inputs(&self) -> Value {
        json!(self.rows())
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub const fn checking(&self) -> bool {
        self.checking
    }

    pub fn preview(&self) -> Value {
        self.preview.clone()
    }

    pub const fn previewing(&self) -> bool {
        self.previewing
    }

    pub fn guided(&self) -> Value {
        self.guided.json()
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().inputs.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    #[qslot]
    pub fn load(&mut self, check: bool) {
        log::debug!("reading flake.lock (check upstream: {check})");
        self.checking = check;
        let upstream = if check {
            Upstream::Check
        } else {
            Upstream::Skip
        };

        self.hub.load_lock(self.flake.clone(), upstream);
        self.state_changed();
    }

    #[qslot]
    pub fn preview_update(&mut self) {
        if !self.previewing {
            self.previewing = true;
            self.preview = Value::Null;
            self.hub.preview_update();
            self.state_changed();
        }
    }

    #[qslot]
    pub fn guided_start(&self) -> String {
        message_of(self.hub.guided_start())
    }

    #[qslot]
    pub fn guided_apply(&self, mode: String) -> String {
        mode.parse::<Mode>().map_or_else(
            |_unknown| format!("\"{mode}\" cannot be applied."),
            |mode| message_of(self.hub.guided_apply(mode)),
        )
    }

    #[qslot]
    pub fn guided_put_back(&self) -> String {
        self.guided
            .lock_change()
            .map(|change| message_of(self.hub.put_lock_back(change)))
            .unwrap_or_default()
    }

    #[qslot]
    pub fn guided_start_over(&mut self) {
        self.guided.start_over();
        self.preview_update();
        self.state_changed();
    }
}

fn message_of(started: Result<(), HubError>) -> String {
    started
        .err()
        .map(|error| error.to_string())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
