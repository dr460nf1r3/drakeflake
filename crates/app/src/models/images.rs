#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;

use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::{Hub, ImagesMsg};
use crate::models::vec_model::handle_all;
use crate::models::{OpenFolderError, open_folder};

struct BuiltImage {
    file: PathBuf,
    format: String,
}

#[derive(Default)]
pub struct ImagesModel {
    hub: Arc<Hub>,
    /// The host of the last request. An answer about another one is dropped.
    asked: Option<String>,
    formats: Vec<String>,
    error: String,
    loading: bool,
    saving: bool,
    built: Option<BuiltImage>,
}

impl ImagesModel {
    pub fn new(hub: Arc<Hub>) -> Self {
        Self {
            hub,
            ..Self::default()
        }
    }

    fn handle(&mut self, message: ImagesMsg) {
        match message {
            ImagesMsg::Reset => {
                self.formats.clear();
                self.error.clear();
                self.loading = false;
            }
            ImagesMsg::Formats { host, result: _ } if host != self.asked => {
                log::debug!("dropping the image formats of {host:?}");
            }
            ImagesMsg::Formats { host: _, result } => {
                self.loading = false;
                match result {
                    Ok(formats) => {
                        self.formats = formats;
                        self.error.clear();
                    }
                    Err(error) => self.error = error.to_string(),
                }
            }
            ImagesMsg::Saved => self.saving = false,
            ImagesMsg::Built { format, file } => self.built = Some(BuiltImage { file, format }),
        }
    }

    fn require_built(&self) -> Option<&BuiltImage> {
        let built = self.built.as_ref();
        if built.is_none() {
            self.hub.log_warn("No image has been built yet.");
        }

        built
    }
}

#[qobject]
impl ImagesModel {
    qproperty!("formats", Read = formats, Notify = state_changed);
    qproperty!("error", Read = error, Notify = state_changed);
    qproperty!("loading", Read = loading, Notify = state_changed);
    qproperty!("saving", Read = saving, Notify = state_changed);
    qproperty!("file", Read = file, Notify = state_changed);
    qproperty!("format", Read = format, Notify = state_changed);

    pub fn formats(&self) -> Value {
        json!(self.formats)
    }

    pub fn error(&self) -> String {
        self.error.clone()
    }

    pub const fn loading(&self) -> bool {
        self.loading
    }

    pub const fn saving(&self) -> bool {
        self.saving
    }

    pub fn file(&self) -> String {
        self.built
            .as_ref()
            .map(|built| built.file.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    pub fn format(&self) -> String {
        self.built
            .as_ref()
            .map(|built| built.format.clone())
            .unwrap_or_default()
    }

    #[qsignal]
    fn state_changed(&mut self);

    #[qslot]
    pub fn drain(&mut self) {
        let messages = self.hub.mail().images.take();

        if handle_all(self, messages, Self::handle) {
            self.state_changed();
        }
    }

    #[qslot]
    pub fn load_formats(&mut self, host: String) {
        log::debug!("listing image formats of {host:?}");
        self.loading = true;
        self.error.clear();
        self.formats.clear();
        self.asked = Some(host).filter(|host| !host.is_empty());
        self.hub.load_image_formats(self.asked.clone());
        self.state_changed();
    }

    #[qslot]
    pub fn save(&mut self, destination: String) {
        let Some(built) = self.require_built() else {
            return;
        };

        self.hub
            .save_image(built.file.clone(), PathBuf::from(destination));
        self.saving = true;
        self.state_changed();
    }

    #[qslot]
    pub fn show(&self) {
        let Some(built) = self.require_built() else {
            return;
        };

        let Some(folder) = built.file.parent() else {
            self.hub.log_error(OpenFolderError::NoFolder.to_string());
            return;
        };

        if let Err(error) = open_folder(folder) {
            self.hub.log_error(error.to_string());
        }
    }

    #[qslot]
    pub fn start(&self) {
        if let Some(built) = self.require_built() {
            self.hub
                .start_image(built.file.clone(), built.format.clone());
        }
    }
}
