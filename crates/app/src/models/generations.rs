mod comparison;
mod keepers;
mod timeline;
mod upstream;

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
use crate::hub::generations::Generation;
use crate::hub::gitsync::SyncMsg;
use crate::hub::history::HistoryEntry;
use crate::hub::{GenerationsMsg, Hub, Upstream};
use crate::models::relay::{Relay, SystemNote};
use crate::models::vec_model::handle_all;

struct Scanned<T> {
    value: Option<T>,
    loading: bool,
}

impl<T> Default for Scanned<T> {
    fn default() -> Self {
        Self {
            value: None,
            loading: false,
        }
    }
}

impl<T> Scanned<T> {
    fn arrived(&mut self, value: T) {
        self.value = Some(value);
        self.loading = false;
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
    generations: Scanned<Vec<Generation>>,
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
            GenerationsMsg::Generations(found) => self.generations.arrived(found),
            GenerationsMsg::Usage(usage) => self.usage.arrived(usage),
            GenerationsMsg::History(entries) => self.history.arrived(entries),
            GenerationsMsg::Timeline(found) => self.timeline.arrived(found),
            GenerationsMsg::Keepers(found) => self.kept.arrived(found),
            GenerationsMsg::StoreChanged => self.kept.forget(),
            GenerationsMsg::Revisions(target, found) => {
                self.compared.revisions_arrived(target, found);
            }
            GenerationsMsg::Compared(result) => self.compared.arrived(result),
            GenerationsMsg::Git(SyncMsg::Read(found)) => {
                let flake = self.hub.target().map(|target| target.flake);
                self.git.arrived(found, flake);
            }
            GenerationsMsg::Git(SyncMsg::Stopped(reason)) => self.git.stopped(reason),
            GenerationsMsg::Git(SyncMsg::Pulled) => self.pulled(),
        }
    }

    fn pulled(&self) {
        if let Some(target) = self.hub.target() {
            self.hub.load_lock(target.flake, Upstream::Skip);
        }

        self.relay.system.post(SystemNote::Reload);
    }
}

#[qobject]
impl GenerationsModel {
    qproperty!("generations", Read = generations, Notify = state_changed);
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
        self.generations.value(json!([]))
    }

    pub const fn generations_loading(&self) -> bool {
        self.generations.loading
    }

    pub fn cleanup_info(&self) -> Value {
        self.usage.value(json!({}))
    }

    pub const fn cleanup_loading(&self) -> bool {
        self.usage.loading
    }

    pub fn history(&self) -> Value {
        self.history.value(json!([]))
    }

    pub const fn history_loading(&self) -> bool {
        self.history.loading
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
        self.generations.loading = true;
        self.hub.load_generations();
        self.state_changed();
    }

    #[qslot]
    pub fn load_timeline(&mut self) {
        if !self.timeline.is_loading() {
            self.timeline.start();
            self.hub.load_timeline();
            self.state_changed();
        }
    }

    #[qslot]
    pub fn package_history(&self, query: String) -> Value {
        self.timeline.find(&query)
    }

    #[qslot]
    pub fn load_cleanup_info(&mut self) {
        self.usage.loading = true;
        self.hub.load_usage();
        self.state_changed();
    }

    /// `again` reads the whole store, which takes some seconds.
    #[qslot]
    pub fn load_keepers(&mut self, again: bool) {
        self.kept.start();
        let known = self.kept.store().filter(|_| !again);
        self.hub.load_keepers(known);
        self.state_changed();
    }

    /// `keep`, `release` or `remove` for the row with this `id`.
    #[qslot]
    pub fn change_keeper(&mut self, id: String, action: String) {
        if let Some((change, store)) = self.kept.change(&id, &action) {
            log::info!("{action} {id}");
            self.kept.start();
            self.hub.change_links(change, store);
            self.state_changed();
        }
    }

    #[qslot]
    pub fn cleanup_preview(&self, keep: i32, days: i32, keep_shells: bool) -> Value {
        self.kept.preview(keep, days, dev_shells(keep_shells))
    }

    #[qslot]
    pub fn load_history(&mut self) {
        self.history.loading = true;
        self.hub.load_history();
        self.state_changed();
    }

    #[qslot]
    pub fn load_revisions(&mut self) {
        self.compared.forget_now();
        self.hub.load_revisions();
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
            let token = self.hub.compare_settings(from, to);
            self.compared.start(token);
            self.state_changed();
        }
    }

    #[qslot]
    pub fn cancel_comparison(&self) {
        self.compared.cancel();
    }

    #[qslot]
    pub fn load_git(&self) {
        self.hub.load_git();
    }

    #[qslot]
    pub fn fetch_git(&mut self) {
        self.git.started(self.hub.fetch_git());
        self.state_changed();
    }

    #[qslot]
    pub fn pull_git(&mut self) {
        self.git.started(self.hub.pull_git());
        self.state_changed();
    }

    #[qslot]
    pub fn dismiss_git_problem(&mut self) {
        self.git.stopped(String::new());
        self.state_changed();
    }

    #[qslot]
    pub fn remove_tried(&self) {
        let count = crate::hub::cleanup::remove_tried();
        self.hub.log(format!(
            "Removed {count} tried package(s). The next clean-up frees their space."
        ));
    }
}
