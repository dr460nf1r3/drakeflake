mod comparison;
mod keepers;
mod timeline;
mod upstream;

use core::convert::Infallible;
use std::sync::Arc;

use comparison::Compared;
use keepers::Kept;
pub use keepers::dev_shells;
use qtbridge::qobject;
use serde::Serialize;
use serde_json::{Value, json};
use timeline::History;
use upstream::Followed;

use crate::hub::cleanup::Usage;
use crate::hub::comparison::Side;
use crate::hub::generations::Listing;
use crate::hub::gitsync::SyncMsg;
use crate::hub::history::HistoryEntry;
use crate::hub::{self, GenerationsMsg, Hub, Reply, Request, Upstream, gitsync, lock, scans};
use crate::models::relay::{Relay, SystemNote};
use crate::models::vec_model::handle_all;

struct Scanned<T> {
    value: Option<T>,
    request: Request,
}

impl<T> Default for Scanned<T> {
    fn default() -> Self {
        Self {
            value: None,
            request: Request::default(),
        }
    }
}

impl<T> Scanned<T> {
    fn arrived(&mut self, reply: Reply<T, Infallible>) {
        if let Some(value) = self.request.answer(reply) {
            self.value = Some(value);
        }
    }

    fn reset(&mut self) {
        self.value = None;
        self.request.reset();
    }
}

impl<T: Serialize> Scanned<T> {
    fn value(&self, empty: Value) -> Value {
        self.value.as_ref().map_or(empty, |value| json!(value))
    }
}

#[derive(Default)]
pub struct GenerationsModel {
    hub: Arc<Hub>,
    relay: Arc<Relay>,
    generations: Scanned<Listing>,
    usage: Scanned<Usage>,
    history: Scanned<Vec<HistoryEntry>>,
    timeline: History,
    kept: Kept,
    compared: Compared,
    git: Followed,
}

impl GenerationsModel {
    pub fn new(hub: Arc<Hub>, relay: Arc<Relay>) -> Self {
        Self {
            hub,
            relay,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: GenerationsMsg) {
        match message {
            GenerationsMsg::Reset => {
                self.generations.reset();
                self.usage.reset();
                self.history.reset();
                self.timeline.reset();
                self.kept.reset();
                self.compared.reset();
            }
            GenerationsMsg::Loaded(found) => self.generations.value = Some(found),
            GenerationsMsg::Generations(found) => self.generations.arrived(found),
            GenerationsMsg::Usage(usage) => self.usage.arrived(usage),
            GenerationsMsg::History(entries) => self.history.arrived(entries),
            GenerationsMsg::Timeline(found) => self.timeline.arrived(found),
            GenerationsMsg::Keepers(found) => self.kept.arrived(found),
            GenerationsMsg::StoreChanged => self.kept.forget(),
            GenerationsMsg::Revisions(found) => self.compared.revisions_arrived(found),
            GenerationsMsg::Compared(result) => self.compared.arrived(result),
            GenerationsMsg::Git(SyncMsg::Read(found)) => self.git.arrived(found),
            GenerationsMsg::Git(SyncMsg::Stopped(reason)) => self.git.stopped(reason),
            GenerationsMsg::Git(SyncMsg::Pulled) => self.pulled(),
        }
    }

    fn pulled(&self) {
        if let Some(target) = self.hub.target() {
            lock::load(&self.hub, target.flake, Upstream::Skip);
        }

        self.relay.system.post(SystemNote::Reload);
    }
}

#[qobject]
impl GenerationsModel {
    qproperty!("generations", Read = generations, Notify = state_changed);
    qproperty!("running", Read = running, Notify = state_changed);
    qproperty!(
        "generations_loading",
        Read = generations_loading,
        Notify = state_changed
    );
    qproperty!("cleanup_info", Read = cleanup_info, Notify = state_changed);
    qproperty!(
        "cleanup_loading",
        Read = cleanup_loading,
        Notify = state_changed
    );
    qproperty!("history", Read = history, Notify = state_changed);
    qproperty!(
        "history_loading",
        Read = history_loading,
        Notify = state_changed
    );

    qproperty!(
        "timeline_loading",
        Read = timeline_loading,
        Notify = state_changed
    );
    qproperty!(
        "timeline_error",
        Read = timeline_error,
        Notify = state_changed
    );

    qproperty!("keepers", Read = keepers, Notify = keepers_changed);
    qproperty!(
        "keepers_loading",
        Read = keepers_loading,
        Notify = state_changed
    );

    qproperty!("revisions", Read = revisions, Notify = state_changed);
    qproperty!("comparison", Read = comparison, Notify = state_changed);
    qproperty!("comparing", Read = comparing, Notify = state_changed);
    qproperty!(
        "comparison_error",
        Read = comparison_error,
        Notify = state_changed
    );

    qproperty!("git_status", Read = git_status, Notify = state_changed);
    qproperty!("git_behind", Read = git_behind, Notify = state_changed);
    qproperty!("git_problem", Read = git_problem, Notify = state_changed);

    pub fn git_status(&self) -> Value {
        self.git.value()
    }

    pub fn git_behind(&self) -> i32 {
        self.git.behind()
    }

    pub fn git_problem(&self) -> String {
        self.git.problem()
    }

    pub const fn timeline_loading(&self) -> bool {
        self.timeline.is_loading()
    }

    pub fn timeline_error(&self) -> String {
        self.timeline.error()
    }

    pub fn revisions(&self) -> Value {
        self.compared.revisions()
    }

    pub fn comparison(&self) -> Value {
        self.compared.value()
    }

    pub const fn comparing(&self) -> bool {
        self.compared.is_running()
    }

    pub fn comparison_error(&self) -> String {
        self.compared.error()
    }

    pub fn keepers(&self) -> Value {
        self.kept.value().clone()
    }

    pub const fn keepers_loading(&self) -> bool {
        self.kept.is_loading()
    }

    pub fn generations(&self) -> Value {
        self.generations
            .value
            .as_ref()
            .map_or_else(|| json!([]), |found| json!(found.generations))
    }

    pub fn running(&self) -> Value {
        self.generations
            .value
            .as_ref()
            .map_or(Value::Null, |found| {
                json!({
                    "of_this_host": found.of_this_host,
                    "id": found.running().map(|generation| generation.id),
                    "version": found.version.as_deref().unwrap_or_default(),
                })
            })
    }

    pub const fn generations_loading(&self) -> bool {
        self.generations.request.is_running()
    }

    pub fn cleanup_info(&self) -> Value {
        self.usage.value(json!({}))
    }

    pub const fn cleanup_loading(&self) -> bool {
        self.usage.request.is_running()
    }

    pub fn history(&self) -> Value {
        self.history.value(json!([]))
    }

    pub const fn history_loading(&self) -> bool {
        self.history.request.is_running()
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qsignal]
    fn keepers_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().generations.take();

        let keepers = messages
            .iter()
            .any(|message| matches!(message, GenerationsMsg::Keepers(_)));

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }

        if keepers {
            self.keepers_changed();
        }
    }

    #[qslot]
    pub fn load_generations(&mut self) {
        self.generations
            .request
            .ask((), scans::load_generations(&self.hub));
        self.state_changed();
    }

    #[qslot]
    pub fn load_timeline(&mut self) {
        if !self.timeline.is_loading() {
            self.timeline.start(scans::load_timeline(&self.hub));
            self.state_changed();
        }
    }

    #[qslot]
    pub fn package_history(&self, query: String) -> Value {
        self.timeline.find(&query)
    }

    #[qslot]
    pub fn load_cleanup_info(&mut self) {
        self.usage.request.ask((), scans::load_usage(&self.hub));
        self.state_changed();
    }

    /// `again` reads the whole store, which takes some seconds.
    #[qslot]
    pub fn load_keepers(&mut self, again: bool) {
        let known = self.kept.store().filter(|_| !again);
        self.kept.start(hub::keepers::load(&self.hub, known));
        self.state_changed();
    }

    /// `keep`, `release` or `remove` for the row with this `id`.
    #[qslot]
    pub fn change_keeper(&mut self, id: String, action: String) {
        if let Some((change, store)) = self.kept.change(&id, &action) {
            log::info!("{action} {id}");
            self.kept
                .start(hub::keepers::change(&self.hub, change, store));
            self.state_changed();
        }
    }

    #[qslot]
    pub fn cleanup_preview(&self, keep: i32, days: i32, keep_shells: bool) -> Value {
        self.kept.preview(keep, days, dev_shells(keep_shells))
    }

    #[qslot]
    pub fn load_history(&mut self) {
        self.history.request.ask((), scans::load_history(&self.hub));
        self.state_changed();
    }

    #[qslot]
    pub fn load_revisions(&mut self) {
        self.compared.revisions_asked();
        hub::comparison::load_revisions(&self.hub);
        self.state_changed();
    }

    /// Each side is the hash of a commit, or `now`.
    #[qslot]
    pub fn compare(&mut self, from: String, to: String) {
        let (Some(from), Some(to)) = (Side::parse(&from), Side::parse(&to)) else {
            log::warn!("ignoring a comparison of {from:?} with {to:?}");
            return;
        };

        if !self.compared.is_running() {
            self.compared
                .start(hub::comparison::start(&self.hub, from, to));
            self.state_changed();
        }
    }

    #[qslot]
    pub fn cancel_comparison(&mut self) {
        self.compared.cancel();
    }

    #[qslot]
    pub fn load_git(&self) {
        gitsync::load(&self.hub);
    }

    #[qslot]
    pub fn fetch_git(&mut self) {
        self.git.started(gitsync::fetch(&self.hub));
        self.state_changed();
    }

    #[qslot]
    pub fn pull_git(&mut self) {
        self.git.started(gitsync::pull(&self.hub));
        self.state_changed();
    }

    #[qslot]
    pub fn dismiss_git_problem(&mut self) {
        self.git.stopped(String::new());
        self.state_changed();
    }

    #[qslot]
    pub fn remove_tried(&self) {
        let count = hub::cleanup::remove_tried();
        self.hub.log(if count == 1 {
            "Removed 1 tried package. The next cleanup frees its space.".to_owned()
        } else {
            format!("Removed {count} tried packages. The next cleanup frees their space.")
        });
    }
}

#[cfg(test)]
mod tests;
