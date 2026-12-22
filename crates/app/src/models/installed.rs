mod rows;

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_closure::Closure;
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::{Hub, InstalledMsg};
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct InstalledModel {
    hub: Arc<Hub>,
    roots: Vec<PathBuf>,
    closure: Closure,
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
        self.loading = false;

        match message {
            InstalledMsg::Read(roots, closure) => {
                self.roots = roots;
                self.closure = closure;
                self.error.clear();
            }
            InstalledMsg::Unchanged => {}
            InstalledMsg::Failed(error) => {
                self.roots.clear();
                self.closure = Closure::default();
                self.error = error.to_string();
            }
        }
    }
}

#[qobject]
impl InstalledModel {
    qproperty!("loading", Read = loading, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("count", Read = count, Notify = state_changed);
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

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().installed.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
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
