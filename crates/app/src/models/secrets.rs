mod declare;
mod host;
mod names;
mod planned;
mod rows;
mod usage;

use std::path::PathBuf;
use std::sync::Arc;

use declare::{DeclareError, Host, Request, Setting};
pub use names::{SecretName, used_secret};
use planned::Planned;
use qtbridge::qobject;
use serde_json::{Value, json};
pub use usage::takes_secret;

use crate::hub::{
    ChangesMsg, Declared, Hub, PlacedSecret, SecretFile, SecretsMsg, SopsAction, secrets,
};
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct SecretsModel {
    hub: Arc<Hub>,
    files: Option<Vec<SecretFile>>,
    declared: Option<Declared>,
    has_rules: bool,
    request: crate::hub::Request,
    error: String,
}

impl SecretsModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: SecretsMsg) {
        match message {
            SecretsMsg::Reset => {
                self.files = None;
                self.declared = None;
                self.has_rules = false;
                self.request.reset();
                self.error.clear();
            }
            SecretsMsg::Files { files, has_rules } => {
                self.files = Some(files);
                self.has_rules = has_rules;
            }
            SecretsMsg::Declared(reply) => {
                if let Some(declared) = self.request.answer(reply) {
                    self.declared = Some(*declared);
                }
            }
            SecretsMsg::Failed(error) => self.error = error.to_string(),
        }
    }

    fn planned(&self) -> Planned {
        Planned::of(
            &self.hub.staged_plan(),
            self.files.as_deref().unwrap_or_default(),
            self.declared.as_ref(),
            secrets::entry_folder(&self.hub).as_deref(),
        )
    }

    fn secrets(&self) -> &[PlacedSecret] {
        self.declared
            .as_ref()
            .map_or(&[], |declared| declared.secrets.as_slice())
    }

    fn settings_of(&self, request: &Request) -> Result<Vec<Setting>, DeclareError> {
        declare::settings(
            request,
            &Host {
                declared: self.declared.as_ref().ok_or(DeclareError::Unread)?,
                planned: &self.planned(),
                files: self.files.as_deref().unwrap_or_default(),
                folder: secrets::entry_folder(&self.hub).as_deref(),
                whole_system: self.hub.capabilities().whole_system(),
            },
        )
    }

    /// The staged changes belong to another model, so they go through its mailbox.
    fn stage(&self, settings: Result<Vec<Setting>, impl ToString>) -> String {
        settings.map_or_else(
            |error| error.to_string(),
            |settings| {
                self.hub.mail().changes.post(ChangesMsg::Options(settings));
                String::new()
            },
        )
    }

    fn act(&mut self, action: SopsAction, files: &Value) {
        let files = files
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(PathBuf::from)
            .collect();

        self.error.clear();
        secrets::run(&self.hub, action, files);
        self.state_changed();
    }
}

#[qobject]
impl SecretsModel {
    qproperty!("ready", Read = ready, Notify = state_changed);
    qproperty!("reading", Read = reading, Notify = state_changed);
    qproperty!("has_rules", Read = has_rules, Notify = state_changed);
    qproperty!(
        "declared_error",
        Read = declared_error,
        Notify = state_changed
    );
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("host", Read = host, Notify = state_changed);

    pub const fn ready(&self) -> bool {
        self.files.is_some()
    }

    pub const fn reading(&self) -> bool {
        self.request.is_running()
    }

    pub const fn has_rules(&self) -> bool {
        self.has_rules
    }

    pub fn declared_error(&self) -> String {
        self.request.error()
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub fn host(&self) -> Value {
        host::host_json(self.declared.as_ref(), self.hub.capabilities())
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().secrets.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    #[qslot]
    pub fn load(&mut self) {
        secrets::load_files(&self.hub);
        self.request.ask((), secrets::load_declared(&self.hub));
        self.state_changed();
    }

    #[qslot]
    pub fn refresh_files(&self) {
        secrets::load_files(&self.hub);
    }

    #[qslot]
    pub fn search(&self, query: String) -> Value {
        rows::search(
            self.files.as_deref().unwrap_or_default(),
            self.declared.as_ref().map(|host| host.secrets.as_slice()),
            &self.planned(),
            &query.to_lowercase(),
        )
    }

    #[qslot]
    pub fn edit(&mut self, files: Value) {
        self.act(SopsAction::Edit, &files);
    }

    #[qslot]
    pub fn update_keys(&mut self, files: Value) {
        self.act(SopsAction::UpdateKeys, &files);
    }

    #[qslot]
    pub fn create(&mut self, name: String) -> String {
        self.error.clear();

        secrets::create(&self.hub, &name)
            .err()
            .map_or_else(String::new, |error| error.to_string())
    }

    /// Returns why nothing was staged, or an empty text.
    #[qslot]
    pub fn declare(&self, request: Value) -> String {
        self.stage(
            serde_json::from_value(request)
                .map_err(|error| error.to_string())
                .and_then(|request| {
                    self.settings_of(&request)
                        .map_err(|error| error.to_string())
                }),
        )
    }

    /// The secrets of the system, whose path an option can take.
    #[qslot]
    pub fn usable(&self) -> Value {
        let planned = self.planned();

        self.secrets()
            .iter()
            .chain(&planned.new)
            .filter(|placed| placed.secret.user.is_none())
            .map(|placed| json!(placed.secret.name))
            .collect()
    }

    #[qslot]
    pub fn takes(&self, option: String) -> bool {
        self.hub.capabilities().whole_system() && takes_secret(&option)
    }

    #[qslot]
    pub fn use_secret(&self, name: String, option: String, type_name: String) -> String {
        let planned = self.planned();

        self.stage(usage::use_in(
            &name,
            &option.into(),
            &type_name,
            &self.hub.staged_plan(),
            self.secrets().iter().chain(&planned.new),
        ))
    }

    /// `user` is empty for a secret of the system.
    #[qslot]
    pub fn remove(&self, user: String, name: String) -> String {
        let user = Some(user.as_str()).filter(|user| !user.is_empty());

        self.stage(usage::remove(
            &SecretName::new(user, &name),
            &self.hub.staged_plan(),
        ))
    }

    #[qslot]
    pub fn add_to_git(&self, file: String) {
        secrets::add_to_git(&self.hub, file.into());
    }

    #[qslot]
    pub fn dismiss_error(&mut self) {
        self.error.clear();
        self.state_changed();
    }
}

#[cfg(test)]
mod tests;
