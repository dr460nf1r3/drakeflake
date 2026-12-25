mod rows;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_closure::{Builds, ByHand, Closure};
use drakeflake_flake::BuildCause;
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::{Hub, InstalledMsg};
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct InstalledModel {
    hub: Arc<Hub>,
    roots: Vec<PathBuf>,
    closure: Arc<Closure>,
    by_hand: Vec<ByHand>,
    /// The closure `builds` was asked for.
    built: Option<Arc<Closure>>,
    builds: Option<Builds>,
    causes: BTreeMap<String, BuildCause>,
    loading: bool,
    error: String,
}

impl InstalledModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: InstalledMsg) {
        match message {
            InstalledMsg::ByHand(found) => {
                self.by_hand = found;
                return;
            }
            InstalledMsg::Builds(found) => {
                self.builds = Some(found);
                self.causes.clear();
                return;
            }
            InstalledMsg::Causes(found) => {
                self.causes = found;
                return;
            }
            InstalledMsg::Read(roots, closure) => {
                self.roots = roots;
                self.closure = Arc::new(closure);
                self.error.clear();
            }
            InstalledMsg::Unchanged => {}
            // A reload of the flake stops the reading too.
            InstalledMsg::Failed(error) if error.is_cancelled() => {}
            InstalledMsg::Failed(error) => {
                self.roots.clear();
                self.closure = Arc::default();
                self.error = error.to_string();
            }
        }

        self.loading = false;
    }
}

#[qobject]
impl InstalledModel {
    qproperty!("loading", Read = loading, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("count", Read = count, Notify = state_changed);
    qproperty!("by_hand", Read = by_hand, Notify = by_hand_changed);
    qproperty!("builds", Read = builds, Notify = builds_changed);
    qproperty!("total_size", Read = total_size, Notify = state_changed);

    pub const fn loading(&self) -> bool {
        self.loading
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub fn count(&self) -> i32 {
        i32::try_from(self.closure.packages().count()).unwrap_or(i32::MAX)
    }

    pub fn total_size(&self) -> Value {
        json!(self.closure.total())
    }

    pub fn by_hand(&self) -> Value {
        rows::by_hand(&self.by_hand)
    }

    pub fn builds(&self) -> Value {
        self.builds
            .as_ref()
            .map_or(Value::Null, |builds| rows::builds(builds, &self.causes))
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qsignal]
    fn by_hand_changed(&mut self);

    #[qsignal]
    fn builds_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        // The list of the page starts anew with `state_changed`, so the builds do not touch it.
        let (builds, messages): (Vec<_>, Vec<_>) = self
            .hub
            .mail()
            .installed
            .take()
            .into_iter()
            .partition(|message| {
                matches!(message, InstalledMsg::Builds(_) | InstalledMsg::Causes(_))
            });

        if handle_all(self, builds, Self::handle) {
            self.builds_changed();
        }

        let by_hand = messages
            .iter()
            .any(|message| matches!(message, InstalledMsg::ByHand(_)));

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }

        if by_hand {
            self.by_hand_changed();
        }
    }

    #[qslot]
    pub fn load(&mut self) {
        if !self.loading {
            self.loading = true;
            self.hub.load_installed(self.roots.clone());
            self.state_changed();
        }
    }

    #[qslot]
    pub fn load_builds(&mut self) {
        let known = self.built.as_ref();

        if !known.is_some_and(|known| Arc::ptr_eq(known, &self.closure)) {
            self.built = Some(Arc::clone(&self.closure));
            self.hub.load_builds(Arc::clone(&self.closure));
        }
    }

    /// The reason when the log cannot be shown.
    #[qslot]
    pub fn show_build_log(&self, path: String) -> String {
        self.hub
            .show_build_log(&path)
            .err()
            .map_or_else(String::new, |error| error.to_string())
    }

    #[qslot]
    pub fn load_by_hand(&self) {
        self.hub.load_by_hand();
    }

    /// The reason when it cannot be removed.
    #[qslot]
    pub fn remove_by_hand(&self, element: String) -> String {
        self.by_hand
            .iter()
            .find(|package| package.element == element)
            .map_or(Ok(()), |package| self.hub.remove_by_hand(package.clone()))
            .err()
            .map_or_else(String::new, |error| error.to_string())
    }

    /// `order` is `freed`, `size` or `name`.
    #[qslot]
    pub fn search(&self, query: String, order: String, several: bool) -> Value {
        rows::search(&self.closure, &query, &order, several)
    }

    #[qslot]
    pub fn reasons(&self, path: String) -> Value {
        rows::reasons(&self.closure, &path)
    }
}
