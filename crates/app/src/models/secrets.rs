mod rows;

use std::path::PathBuf;
use std::sync::Arc;

use drakeflake_flake::Target;
use qtbridge::qobject;
use serde_json::Value;

use crate::hub::{Hub, PlacedSecret, SecretFile, SecretsMsg, SopsAction};
use crate::models::vec_model::handle_all;

#[derive(Default)]
pub struct SecretsModel {
    hub: Arc<Hub>,
    target: Option<Target>,
    files: Option<Vec<SecretFile>>,
    declared: Option<Vec<PlacedSecret>>,
    declared_error: String,
    has_rules: bool,
    reading: bool,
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
                self.target = None;
                self.files = None;
                self.declared = None;
                self.declared_error.clear();
                self.has_rules = false;
                self.reading = false;
                self.error.clear();
            }
            SecretsMsg::NoTarget => self.reading = false,
            SecretsMsg::Files {
                target,
                files,
                has_rules,
            } => {
                if target != self.target {
                    self.declared = None;
                    self.error.clear();
                }

                self.target = target;
                self.files = Some(files);
                self.has_rules = has_rules;
            }
            SecretsMsg::Declared(result) => {
                self.reading = false;

                match result {
                    Ok(declared) => {
                        self.declared = Some(declared);
                        self.declared_error.clear();
                    }
                    Err(error) if error.is_cancelled() => {}
                    Err(error) => self.declared_error = error.to_string(),
                }
            }
            SecretsMsg::Failed(error) => self.error = error.to_string(),
        }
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
        self.hub.run_sops(action, files);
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

    pub const fn ready(&self) -> bool {
        self.files.is_some()
    }

    pub const fn reading(&self) -> bool {
        self.reading
    }

    pub const fn has_rules(&self) -> bool {
        self.has_rules
    }

    pub fn declared_error(&self) -> String {
        self.declared_error.clone()
    }

    pub fn error(&self) -> String {
        self.error.clone()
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
        self.reading = true;
        self.hub.load_secret_files();
        self.hub.load_declared_secrets();
        self.state_changed();
    }

    #[qslot]
    pub fn refresh_files(&self) {
        self.hub.load_secret_files();
    }

    #[qslot]
    pub fn search(&self, query: String) -> Value {
        rows::search(
            self.files.as_deref().unwrap_or_default(),
            self.declared.as_deref(),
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

        self.hub
            .create_secret_file(&name)
            .err()
            .map_or_else(String::new, |error| error.to_string())
    }

    #[qslot]
    pub fn add_to_git(&self, file: String) {
        self.hub.track_secret_file(file.into());
    }

    #[qslot]
    pub fn dismiss_error(&mut self) {
        self.error.clear();
        self.state_changed();
    }
}

#[cfg(test)]
mod tests;
