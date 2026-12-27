use std::path::{Path, PathBuf};
use std::sync::Arc;

use drakeflake_catalog::{App, Catalog, Languages};
use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::catalog::{CatalogMsg, Loaded};
use crate::hub::qml_path::file_url;
use crate::hub::{Hub, catalog};
use crate::models::vec_model::handle_all;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum State {
    #[default]
    Loading,
    Absent,
    /// Waits for the package index.
    Waiting,
    Ready,
    Failed,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Newer {
    #[default]
    NotAsked,
    Asked,
    Found,
}

#[derive(Default)]
pub struct CatalogModel {
    hub: Arc<Hub>,
    languages: Languages,
    state: State,
    shown: Option<Catalog>,
    icons: PathBuf,
    downloading: bool,
    newer: Newer,
    error: String,
    revision: i32,
}

impl State {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Loading => "loading",
            Self::Absent => "absent",
            Self::Waiting => "waiting",
            Self::Ready => "ready",
            Self::Failed => "failed",
        }
    }
}

impl CatalogModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: CatalogMsg) {
        match message {
            CatalogMsg::Loaded(Ok(Loaded::Absent)) => self.state = State::Absent,
            CatalogMsg::Loaded(Ok(Loaded::NoPackages)) => self.state = State::Waiting,
            CatalogMsg::Loaded(Ok(Loaded::Shown { catalog, icons })) => self.show(catalog, icons),
            CatalogMsg::Loaded(Err(error)) => {
                self.state = State::Failed;
                self.error = error.to_string();
            }
            CatalogMsg::Downloaded(result) => {
                self.downloading = false;

                match result {
                    Ok(()) => {
                        // The download is offered for every other state until the list is read.
                        if self.state != State::Ready {
                            self.state = State::Loading;
                        }

                        self.newer = Newer::Asked;
                        catalog::load(&self.hub, self.languages.clone());
                    }
                    Err(error) => self.error = error.to_string(),
                }
            }
            CatalogMsg::NewerFound => self.newer = Newer::Found,
        }
    }

    fn show(&mut self, catalog: Catalog, icons: PathBuf) {
        self.state = State::Ready;

        // A new revision scrolls the page back to the top.
        if self.shown.as_ref() != Some(&catalog) {
            self.shown = Some(catalog);
            self.icons = icons;
            self.revision = self.revision.wrapping_add(1);
        }

        if self.newer == Newer::NotAsked {
            self.newer = Newer::Asked;
            catalog::look_for_newer(&self.hub);
        }
    }

    fn apps(&self) -> &[App] {
        self.shown.as_ref().map_or(&[], |shown| &shown.apps)
    }
}

#[qobject]
impl CatalogModel {
    qproperty!("state", Read = state, Notify = state_changed);
    qproperty!("count", Read = count, Notify = state_changed);
    qproperty!("built", Read = built, Notify = state_changed);
    qproperty!("downloading", Read = downloading, Notify = state_changed);
    qproperty!("newer", Read = newer, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("revision", Read = revision, Notify = revision_changed);

    pub fn state(&self) -> String {
        self.state.as_str().to_owned()
    }

    pub fn count(&self) -> i32 {
        crate::models::count_i32(self.apps().len())
    }

    pub fn built(&self) -> String {
        self.shown
            .as_ref()
            .map(|shown| shown.built.clone())
            .unwrap_or_default()
    }

    pub const fn downloading(&self) -> bool {
        self.downloading
    }

    pub fn newer(&self) -> bool {
        self.newer == Newer::Found
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub const fn revision(&self) -> i32 {
        self.revision
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qsignal]
    fn revision_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().catalog.take();
        let before = self.revision;

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }

        if self.revision != before {
            self.revision_changed();
        }
    }

    /// `languages` are the tags the user reads, the preferred one first.
    #[qslot]
    pub fn load(&mut self, languages: Vec<String>) {
        self.languages = Languages::new(&languages);
        catalog::load(&self.hub, self.languages.clone());
    }

    #[qslot]
    pub fn download(&mut self) {
        if !self.downloading {
            log::info!("downloading the list of apps");
            self.downloading = true;
            self.error.clear();
            catalog::download(&self.hub, self.languages.clone());
            self.state_changed();
        }
    }

    /// `category` is empty for all apps.
    #[qslot]
    pub fn search(&self, query: String, category: String) -> Value {
        let category = Value::String(category);
        let query = query.to_lowercase();

        let mut found: Vec<(usize, &App)> = self
            .apps()
            .iter()
            .filter(|app| {
                category == ""
                    || app
                        .categories
                        .iter()
                        .any(|&listed| json!(listed) == category)
            })
            .filter_map(|app| Some((rank(app, query.trim())?, app)))
            .collect();

        found.sort_by_key(|(rank, _)| *rank);
        found
            .into_iter()
            .map(|(_, app)| row(app, &self.icons))
            .collect()
    }

    /// `null` for an app the list does not have. Without an `id` the package has to have one app only.
    #[qslot]
    pub fn app(&self, attr: String, id: String) -> Value {
        let mut found = self
            .apps()
            .iter()
            .filter(|app| app.attr == attr && (id.is_empty() || app.id == id));

        found
            .next()
            .filter(|_| found.next().is_none())
            .map_or(Value::Null, |app| {
                json!({
                    "name": app.name,
                    "summary": app.summary,
                    "icon": icon(app, &self.icons),
                    "theme_icon": app.theme_icon.as_deref().unwrap_or_default(),
                    "description": app.description.join("\n\n"),
                    "homepage": app.homepage.as_deref().unwrap_or_default(),
                })
            })
    }

    #[qslot]
    pub fn dismiss_error(&mut self) {
        self.error.clear();
        self.state_changed();
    }
}

/// Lower is better. `None` when a word of the query is nowhere in the texts.
fn rank(app: &App, query: &str) -> Option<usize> {
    let name = app.name.to_lowercase();
    let texts = format!("{name} {} {}", app.attr, app.summary).to_lowercase();

    query
        .split_whitespace()
        .all(|word| texts.contains(word))
        .then(|| {
            if name.starts_with(query) {
                0
            } else if name.contains(query) {
                1
            } else {
                2
            }
        })
}

fn row(app: &App, icons: &Path) -> Value {
    json!({
        "id": app.id,
        "attr": app.attr,
        "name": app.name,
        "summary": app.summary,
        "icon": icon(app, icons),
        "theme_icon": app.theme_icon.as_deref().unwrap_or_default(),
    })
}

fn icon(app: &App, icons: &Path) -> String {
    app.icon
        .as_ref()
        .map(|name| file_url(&icons.join(name)))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
