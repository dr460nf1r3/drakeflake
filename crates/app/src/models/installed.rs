mod rows;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_closure::{Builds, ByHand, Closure};
use drakeflake_flake::BuildCause;
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::{Hub, InstalledMsg, Request, Unanswered, installed};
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
    request: Request,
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
            InstalledMsg::ByHand(found) => self.by_hand = found,
            InstalledMsg::Builds(found) => {
                self.builds = Some(found);
                self.causes.clear();
            }
            InstalledMsg::Causes(found) => self.causes = found,
            InstalledMsg::Read(reply) => match self.request.settle(reply) {
                Some(((), Ok(Some((roots, closure))))) => {
                    self.roots = roots;
                    self.closure = Arc::new(closure);
                }
                Some(((), Err(error))) => {
                    if matches!(error, Unanswered::Failed(_)) {
                        self.roots.clear();
                        self.closure = Arc::default();
                    }

                    self.request.fail((), &error);
                }
                Some(((), Ok(None))) | None => {}
            },
        }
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
        self.request.is_running()
    }

    pub fn error(&self) -> String {
        self.request.error()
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
        if !self.request.is_running() {
            let ticket = installed::load(&self.hub, self.roots.clone());
            self.request.ask((), ticket);
            self.state_changed();
        }
    }

    #[qslot]
    pub fn load_builds(&mut self) {
        let known = self.built.as_ref();

        if !known.is_some_and(|known| Arc::ptr_eq(known, &self.closure)) {
            self.built = Some(Arc::clone(&self.closure));
            installed::load_builds(&self.hub, Arc::clone(&self.closure));
        }
    }

    /// The reason when the log cannot be shown.
    #[qslot]
    pub fn show_build_log(&self, path: String) -> String {
        installed::show_build_log(&self.hub, &path)
            .err()
            .map_or_else(String::new, |error| error.to_string())
    }

    #[qslot]
    pub fn load_by_hand(&self) {
        installed::load_by_hand(&self.hub);
    }

    /// The reason when it cannot be removed.
    #[qslot]
    pub fn remove_by_hand(&self, element: String) -> String {
        self.by_hand
            .iter()
            .find(|package| package.element == element)
            .map_or(Ok(()), |package| {
                installed::remove_by_hand(&self.hub, package.clone())
            })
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
