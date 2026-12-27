mod details;
mod entries;
mod intent;
mod recommend;
mod rows;
#[cfg(test)]
mod tests;
mod tree;
mod tree_job;
mod values;
mod view;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use drakeflake_render::{OptionName, render_attr_name};
use drakeflake_store::{NamespaceCount, OptionDecl, OptionIndex, ValueSnapshot};
use entries::EntryLists;
use intent::INTENT;
use qtbridge::qobject;
use rows::OptionRow;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tree::{TreeBuild, TreeState};
use values::Refresh;
pub use view::View;

use crate::hub::editor::Location;
use crate::hub::{EvalError, HomeEpoch, Hub};
use crate::models::count_i32;
use crate::models::secrets::takes_secret;
use crate::models::vec_model::{count_arg, vec_list_model};

#[derive(serde::Serialize)]
struct NamespaceRow {
    name: String,
    count: usize,
}

#[derive(Default)]
pub struct OptionModel {
    hub: Arc<Hub>,
    view: View,
    index: Arc<OptionIndex>,
    snapshot: Option<Arc<ValueSnapshot>>,
    evaluated: HashMap<OptionName, Result<Value, EvalError>>,
    pending: HashSet<OptionName>,
    locations: Arc<HashMap<OptionName, Vec<Location>>>,
    matches: Vec<usize>,
    /// What the search text completes to inside of an entry.
    concrete: Vec<OptionDecl>,
    entries: EntryLists,
    rows: Vec<OptionRow>,
    query: String,
    namespace: String,
    only_user: bool,
    show_templated: bool,
    index_error: String,
    values_error: String,
    /// No option holds every word of the search, so the matches hold some of them.
    any_word: bool,
    revision: i32,
    tree: TreeState,
    next_rows: Vec<OptionRow>,
    home_epoch: HomeEpoch,
}

vec_list_model!(
    OptionModel,
    OptionRow,
    rows,
    notify = state_changed,
    next = next_rows,
    page = page
);

impl OptionModel {
    #[must_use = "the model is only built"]
    pub fn with_view(hub: Arc<Hub>, view: View) -> Self {
        Self {
            hub,
            view,
            only_user: view == View::Configured,
            ..Self::default()
        }
    }
}

#[qobject(Base = QListModel)]
impl OptionModel {
    qproperty!("total", Read = total, Notify = state_changed);
    qproperty!("size", Read = size, Notify = state_changed);
    qproperty!("any_word", Read = any_word, Notify = state_changed);
    qproperty!("revision", Read = revision, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("values_error", Read = values_error, Notify = state_changed);
    qproperty!("values_ready", Read = values_ready, Notify = state_changed);
    qproperty!("has_more", Read = has_more, Notify = state_changed);
    qproperty!("all_open", Read = all_open, Notify = state_changed);
    qproperty!(
        "tree_building",
        Read = tree_building,
        Notify = state_changed
    );

    pub fn total(&self) -> i32 {
        if self.view.is_tree() {
            return count_i32(self.tree.positions.len());
        }

        count_i32(self.concrete.len() + self.matches.len())
    }

    pub fn size(&self) -> i32 {
        count_i32(self.index.len())
    }

    pub const fn any_word(&self) -> bool {
        self.any_word
    }

    pub const fn revision(&self) -> i32 {
        self.revision
    }

    pub fn error(&self) -> String {
        self.index_error.clone()
    }

    pub fn values_error(&self) -> String {
        self.values_error.clone()
    }

    pub const fn values_ready(&self) -> bool {
        self.snapshot.is_some()
    }

    pub const fn has_more(&self) -> bool {
        self.rows.len() < self.concrete.len() + self.matches.len()
    }

    pub fn all_open(&self) -> bool {
        self.tree.collapsed.is_empty()
    }

    pub const fn tree_building(&self) -> bool {
        matches!(self.tree.build, TreeBuild::Building(_))
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.view.mailbox(self.hub.mail()).take();

        if messages.is_empty() {
            return;
        }

        log::debug!(
            "{:?} options mailbox: {} messages",
            self.view,
            messages.len()
        );

        let refresh = messages
            .into_iter()
            .map(|message| self.handle(message))
            .fold(Refresh::Nothing, Refresh::max);

        match refresh {
            Refresh::Search => self.refresh(),
            Refresh::Values => self.refresh_values(),
            Refresh::Nothing => self.bump(),
        }
    }

    #[qslot]
    pub fn search(&mut self, query: String) {
        if self.query != query {
            self.query = query;
            self.refresh();
        }
    }

    #[qslot]
    pub fn set_namespace(&mut self, namespace: String) {
        if self.namespace != namespace {
            log::debug!("{:?} options area: {namespace:?}", self.view);
            self.namespace = namespace;
            self.refresh();
        }
    }

    #[qslot]
    pub fn set_only_user(&mut self, only_user: bool) {
        let effective = only_user || self.view == View::Configured;

        if self.only_user != effective {
            log::debug!("{:?} options only set: {effective}", self.view);
            self.only_user = effective;
            self.refresh();
        }
    }

    #[qslot]
    pub fn set_show_templated(&mut self, show_templated: bool) {
        if self.show_templated != show_templated {
            log::debug!("{:?} options templated: {show_templated}", self.view);
            self.show_templated = show_templated;
            self.refresh();
        }
    }

    #[qslot]
    pub fn load_more(&mut self) {
        self.append_page();
    }

    #[qslot]
    pub fn top(&self, query: String, count: i32) -> Value {
        json!(self.top_matches(query.trim(), count_arg(count)))
    }

    /// What fits a search in the user's own words, best first.
    #[qslot]
    pub fn related(&self, query: String, count: i32) -> Value {
        json!(self.related_hits(&INTENT, &query, count_arg(count)))
    }

    /// The options `recommendations` reads.
    #[qslot]
    pub fn recommendation_options(&self) -> Value {
        json!(recommend::options_read(self.hub.capabilities().kind))
    }

    /// `touched` are the options of `recommendation_options` that are managed or staged here.
    #[qslot]
    pub fn recommendations(&self, generations: i32, nixpkgs_days: i32, touched: Value) -> Value {
        self.recommended(generations, nixpkgs_days, &list(touched))
    }

    /// The options `hardware_checks` reads for the `signs` of the hardware.
    #[qslot]
    #[expect(clippy::unused_self, reason = "qtbridge slots are methods")]
    pub fn hardware_options(&self, signs: Value) -> Value {
        json!(recommend::hardware::options_checked(&list(signs)))
    }

    /// `touched` are the options of `hardware_options` that are managed or staged here.
    #[qslot]
    pub fn hardware_checks(&self, signs: Value, touched: Value) -> Value {
        self.checked_hardware(&list(signs), &list(touched))
    }

    #[qslot]
    pub fn namespaces(&self) -> Value {
        namespace_rows(
            self.index
                .namespaces_by(|info| self.view.namespace_of(info)),
        )
    }

    #[qslot]
    pub fn open_tree(&mut self) {
        self.show_first_time();
    }

    #[qslot]
    pub fn toggle_folder(&mut self, path: String) {
        if !self.tree.collapsed.remove(&path) {
            self.tree.collapsed.insert(path);
        }

        self.show_tree();
    }

    #[qslot]
    pub fn collapse_all(&mut self) {
        self.tree.collapsed = self.top_folders().collect();
        self.show_tree();
    }

    #[qslot]
    pub fn expand_all(&mut self) {
        self.tree.collapsed.clear();
        self.show_tree();
    }

    #[qslot]
    pub fn details(&self, name: String) -> Value {
        self.details_value(&name.into())
    }

    /// The `enable` option of the module for a package, below `prefix`. Empty without one.
    #[qslot]
    pub fn module_for(&self, attr: String, prefix: String) -> String {
        self.index
            .module_of(&prefix, &attr)
            .map(|enable| enable.name.to_string())
            .unwrap_or_default()
    }

    /// The options that can read a secret from a file.
    #[qslot]
    pub fn file_options(&self) -> Value {
        self.index
            .iter()
            .filter(|info| !info.templated && !info.read_only && takes_secret(info.name.as_str()))
            .map(|info| json!({ "name": info.name, "type": info.type_name }))
            .collect()
    }

    #[qslot]
    pub fn request_value(&mut self, name: String) {
        let name = OptionName::from(name);

        if name.as_str().is_empty()
            || self.pending.contains(&name)
            || self.index.described(name.as_str()).is_none()
            || self.hub.target().is_none()
        {
            return;
        }

        self.evaluated.remove(&name);
        self.pending.insert(name.clone());
        self.hub.request_value(name);
        self.bump();
    }

    /// The option whose entries lead to `name`. Empty when there is none.
    #[qslot]
    pub fn entry_parent(&self, name: String) -> String {
        self.index
            .entry_parent(&name)
            .unwrap_or_default()
            .to_owned()
    }

    #[qslot]
    #[expect(clippy::unused_self, reason = "qtbridge slots are methods")]
    pub fn entry_name(&self, parent: String, label: String) -> String {
        format!("{parent}.{}", render_attr_name(&label))
    }

    #[qslot]
    pub fn entries(&self, parent: String) -> Value {
        self.entries.value(&parent)
    }

    #[qslot]
    pub fn request_entries(&mut self, parent: String) {
        self.load_entries(parent.into());
    }

    /// The options of one entry, sorted for its form. `staged` are the names that are set in the app.
    #[qslot]
    pub fn entry_fields(&self, entry: String, staged: Value) -> Value {
        self.fields_of(&entry.into(), &staged)
    }

    #[qslot]
    pub fn open_in_editor(&self, file: String, line: i32) {
        crate::hub::editor::open_and_report(&self.hub, file, line);
    }
}

fn list<T>(value: Value) -> Vec<T>
where
    T: DeserializeOwned,
{
    serde_json::from_value(value).unwrap_or_else(|error| {
        log::warn!("invalid list from QML: {error}");
        Vec::new()
    })
}

fn namespace_rows(counts: Vec<NamespaceCount>) -> Value {
    let rows: Vec<NamespaceRow> = counts
        .into_iter()
        .map(|NamespaceCount { name, count }| NamespaceRow { name, count })
        .collect();

    json!(rows)
}
