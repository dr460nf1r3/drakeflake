mod adding;
mod caches;
mod guided;
mod preview;

use std::collections::HashMap;
use std::sync::Arc;

use adding::Adding;
use caches::CacheList;
use drakeflake_flake::lock::{LockedInput, UpdateCheck};
use guided::Guided;
use qtbridge::qobject;
use serde::Serialize;
use serde_json::{Value, json};

use crate::hub::caches::Wanted;
use crate::hub::guided::GuidedMsg;
use crate::hub::{Hub, HubError, InputsMsg, LockReadError, Mode, PreviewNumber, Upstream};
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
    preview_number: PreviewNumber,
    /// What the last preview has to build.
    upcoming: Vec<String>,
    guided: Guided,
    adding: Adding,
    caches: CacheList,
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
                self.forget_target();
                self.guided = Guided::default();
                self.flake = flake;
                self.read_new_flake();
            }
            InputsMsg::Host => {
                self.forget_target();
                self.guided.start_over();
            }
            InputsMsg::Lock { flake, result } if flake == self.flake => self.on_lock(result),
            InputsMsg::Lock { flake, result: _ } => {
                log::debug!("dropping the flake.lock of {flake}: another flake is shown");
            }
            InputsMsg::Checks { flake, checks } if flake == self.flake => {
                // An older check can end after a newer one, and knows the lock from before.
                self.checks.extend(
                    checks
                        .into_iter()
                        .filter(|(input, _)| self.inputs.contains(input))
                        .map(|(input, check)| (input.name, check)),
                );
                self.checking = false;
                log::debug!("upstream checks of {} inputs done", self.checks.len());
            }
            InputsMsg::Checks { flake, checks: _ } => {
                log::debug!("dropping the upstream checks of {flake}: another flake is shown");
            }
            InputsMsg::Updated => self.read_again(),
            InputsMsg::Preview(number, result)
                if self.previewing && number == self.preview_number =>
            {
                self.previewing = false;
                self.preview = preview::json_of(&result);
                self.upcoming = result
                    .map(|found| preview::derivations(&found.upcoming))
                    .unwrap_or_default();
            }
            InputsMsg::Preview(_, _) => log::debug!("dropping the preview of another target"),
            InputsMsg::Guided(message) => self.on_guided(message),
            InputsMsg::Adding(message) => {
                if self.adding.handle(message) {
                    self.read_again();
                }
            }
            InputsMsg::Caches(message) => self.caches.handle(message),
        }
    }

    fn forget_target(&mut self) {
        self.preview = Value::Null;
        self.previewing = false;
        self.adding.stop();
        self.caches.stop_asking();
        self.caches = CacheList::default();
    }

    fn read_new_flake(&mut self) {
        self.checking |= !self.checks.is_empty();
        self.inputs.clear();
        self.checks.clear();
        self.error.clear();

        let upstream = if self.checking {
            Upstream::Check
        } else {
            Upstream::Skip
        };

        self.hub.load_lock(self.flake.clone(), upstream);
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
            self.read_again();
        }
    }

    fn read_again(&mut self) {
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
    qproperty!("adding", Read = adding, Notify = state_changed);
    qproperty!("caches", Read = caches, Notify = state_changed);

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

    pub fn adding(&self) -> Value {
        self.adding.json(&self.flake, &self.inputs)
    }

    pub fn caches(&self) -> Value {
        self.caches.json()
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
            self.preview_number = self.preview_number.next();
            self.hub.preview_update(self.preview_number);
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

    #[qslot]
    pub fn look_up_flake(&mut self, reference: String) {
        self.adding.look_up(&self.hub, &reference);
        self.state_changed();
    }

    #[qslot]
    pub fn plan_input(&mut self, chosen: Value) {
        self.adding.plan(&self.hub, &chosen);
        self.state_changed();
    }

    #[qslot]
    pub fn plan_input_removal(&mut self, name: String) {
        self.adding.plan_removal(&self.hub, name);
        self.state_changed();
    }

    #[qslot]
    pub fn change_inputs(&mut self) {
        self.adding.apply(&self.hub);
        self.state_changed();
    }

    /// Keeps what was read about the flake.
    #[qslot]
    pub fn drop_input_plan(&mut self) {
        self.adding.forget_plan();
        self.state_changed();
    }

    #[qslot]
    pub fn stop_adding(&mut self) {
        self.adding.stop();
        self.state_changed();
    }

    #[qslot]
    pub fn load_caches(&mut self) {
        self.caches.load(&self.hub);
        self.state_changed();
    }

    #[qslot]
    pub fn test_cache(&mut self, address: String) {
        self.caches.test(&self.hub, &address);
        self.state_changed();
    }

    /// An empty name forgets the last answer.
    #[qslot]
    pub fn look_up_cachix(&mut self, name: String) {
        self.caches.look_up(&self.hub, &name);
        self.state_changed();
    }

    /// Without `paths`, asks for what the last preview has to build.
    #[qslot]
    pub fn who_has(&mut self, paths: Vec<String>) {
        let wanted = if paths.is_empty() {
            Wanted::Derivations(self.upcoming.clone())
        } else {
            Wanted::Paths(paths)
        };

        self.caches.ask(&self.hub, wanted);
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
