mod rows;
mod tree;

use std::collections::HashMap;
use std::sync::Arc;

use drakeflake_closure::{Closure, Way};
use qtbridge::qobject;
use rows::DependencyRow;
use serde_json::Value;
use tree::Branch;

use crate::hub::{DependenciesMsg, Hub, Request, dependencies};
use crate::models::count_i32;
use crate::models::vec_model::{count_arg, handle_all, vec_list_model};

/// The package that holds a reference, and the one it refers to.
type Pair = (String, String);

#[derive(Debug, Default)]
enum Wanted {
    #[default]
    Nothing,
    Path(String),
    Name {
        name: String,
        release: String,
    },
}

/// The visible rows of the tree of one package, up or down.
#[derive(Default)]
pub struct DependenciesModel {
    hub: Arc<Hub>,
    running: Option<Arc<Closure>>,
    staged: Option<Arc<Closure>>,
    /// The tree is that of the system **Check Impact** built.
    of_staged: bool,
    wanted: Wanted,
    /// The path that `wanted` stands for in the closure.
    start: Option<String>,
    way: Way,
    /// Only the ways to this path are shown.
    target: Option<String>,
    top: Branch,
    rows: Vec<DependencyRow>,
    evidence: HashMap<Pair, Result<String, String>>,
    asked: Option<Pair>,
    request: Request,
    revision: i32,
}

vec_list_model!(
    DependenciesModel,
    DependencyRow,
    rows,
    notify = state_changed
);

impl DependenciesModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    const fn closure(&self) -> Option<&Arc<Closure>> {
        if self.of_staged {
            self.staged.as_ref()
        } else {
            self.running.as_ref()
        }
    }

    fn handle(&mut self, message: DependenciesMsg) {
        match message {
            DependenciesMsg::Running(closure) => self.running = Some(closure),
            DependenciesMsg::Staged(closure) => self.staged = closure,
            DependenciesMsg::Reset => self.staged = None,
            DependenciesMsg::Evidence(reply) => {
                if let Some(((), answer)) = self.request.settle(reply)
                    && let Some(pair) = self.asked.take()
                {
                    let answer = answer.map_err(|error| error.to_string());
                    self.evidence.insert(pair, answer);
                }

                return;
            }
        }

        self.find_start();
    }

    /// What is open stays open while the package is still there.
    fn find_start(&mut self) {
        let found = self.closure().and_then(|closure| match &self.wanted {
            Wanted::Nothing => None,
            Wanted::Path(path) => closure.package(path),
            Wanted::Name { name, release } => closure.find(name, release),
        });

        let start = found.map(|package| package.path.clone());

        if self.start != start {
            self.start = start;
            self.start_anew();
        }
    }

    fn begin_with(&mut self, wanted: Wanted, of_staged: bool, way: Way) {
        self.wanted = wanted;
        self.of_staged = of_staged;
        self.way = way;
        self.start = None;
        self.find_start();
        self.refresh();
    }
}

#[qobject(Base = QListModel)]
impl DependenciesModel {
    qproperty!("count", Read = row_count, Notify = state_changed);
    qproperty!("status", Read = status, Notify = state_changed);
    qproperty!("of_staged", Read = of_staged, Notify = state_changed);
    qproperty!("way", Read = way, Notify = state_changed);
    qproperty!("wanted", Read = wanted, Notify = state_changed);
    qproperty!("target", Read = target, Notify = state_changed);
    qproperty!("revision", Read = revision, Notify = state_changed);

    pub fn row_count(&self) -> i32 {
        count_i32(self.rows.len())
    }

    // `waiting` for the running system, `unchecked` without a staged one, `missing` when it has no
    // such package, or `ready`.
    pub fn status(&self) -> String {
        let status = match (self.closure(), &self.start) {
            (None, _) if self.of_staged => "unchecked",
            (None, _) => "waiting",
            (Some(_), None) => "missing",
            (Some(_), Some(_)) => "ready",
        };

        status.to_owned()
    }

    pub const fn of_staged(&self) -> bool {
        self.of_staged
    }

    // `users`, `needs` or `kept`.
    pub fn way(&self) -> String {
        let way = match self.way {
            Way::Users => "users",
            Way::Needs => "needs",
            Way::Kept => "kept",
        };

        way.to_owned()
    }

    pub fn wanted(&self) -> String {
        match &self.wanted {
            Wanted::Nothing => String::new(),
            Wanted::Path(path) => path.clone(),
            Wanted::Name { name, release: _ } => name.clone(),
        }
    }

    // The package that the shown ways lead to. Empty while all are shown.
    pub fn target(&self) -> String {
        self.target
            .as_ref()
            .and_then(|path| self.closure()?.package(path))
            .map_or_else(String::new, |package| package.name.label())
    }

    pub const fn revision(&self) -> i32 {
        self.revision
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().dependencies.take();

        if handle_all(self, messages, Self::handle) {
            self.refresh();
        }
    }

    /// Shows what needs a store path of the running system.
    #[qslot]
    pub fn begin(&mut self, path: String) {
        self.begin_with(Wanted::Path(path), false, Way::Users);
    }

    /// Finds the package by its name. An empty `version` fits any.
    #[qslot]
    pub fn begin_named(&mut self, name: String, version: String, of_staged: bool) {
        let wanted = Wanted::Name {
            name,
            release: version,
        };

        self.begin_with(wanted, of_staged, Way::Users);
    }

    /// Makes another package of the tree its first row.
    #[qslot]
    pub fn start_here(&mut self, path: String) {
        self.begin_with(Wanted::Path(path), self.of_staged, self.way);
    }

    /// `way` is one of the values of the property.
    #[qslot]
    pub fn show_way(&mut self, way: String) {
        self.way = match way.as_str() {
            "needs" => Way::Needs,
            "kept" => Way::Kept,
            _ => Way::Users,
        };

        self.start_anew();
        self.refresh();
    }

    #[qslot]
    pub fn toggle(&mut self, row: i32) {
        self.toggle_row(count_arg(row));
        self.refresh();
    }

    /// The first row with this path, or -1.
    #[qslot]
    pub fn first_of(&self, path: String) -> i32 {
        self.rows
            .iter()
            .position(|row| row.path == path)
            .map_or(-1, count_i32)
    }

    /// What can be done with the package, apart from what depends on its row.
    #[qslot]
    pub fn uses(&self, path: String) -> Value {
        self.uses_value(&path)
    }

    /// Finds packages anywhere in the tree, also below closed rows.
    #[qslot]
    pub fn search(&self, query: String) -> Value {
        self.search_value(&query)
    }

    /// Shows only the ways to a package, one of the shortest open. The answer is its row, or -1.
    #[qslot]
    pub fn lead_to(&mut self, path: String) -> i32 {
        self.open_route(&path);
        self.refresh();
        self.first_of(path)
    }

    #[qslot]
    pub fn show_all(&mut self) {
        self.target = None;
        self.refresh();
    }

    /// Asks which file makes a row a dependency, in place of a question that still runs.
    #[qslot]
    pub fn find_evidence(&mut self, row: i32) {
        if let Some((from, to)) = self.pair_of(count_arg(row)) {
            let ticket = dependencies::find_evidence(&self.hub, from.clone(), to.clone());
            self.request.ask((), ticket);
            self.asked = Some((from, to));
            self.refresh();
        }
    }

    #[qslot]
    pub fn cancel_evidence(&mut self) {
        self.request.reset();
        self.asked = None;
        self.refresh();
    }
}

#[cfg(test)]
mod tests;
