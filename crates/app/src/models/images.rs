#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;

use qtbridge::qobject;
use serde_json::{Value, json};

use crate::hub::{Hub, ImagesMsg, Request, images};
use crate::models::vec_model::handle_all;
use crate::models::{OpenFolderError, open_folder};

struct LastImage {
    format: String,
    host: String,
    /// `None` when the build failed.
    built: Option<BuiltImage>,
}

struct BuiltImage {
    file: PathBuf,
    efi: bool,
}

#[derive(Default)]
pub struct ImagesModel {
    hub: Arc<Hub>,
    formats: Vec<String>,
    request: Request,
    saving: bool,
    last: Option<LastImage>,
    /// The VM of the last image did not come up.
    not_started: bool,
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
                self.request.reset();
            }
            ImagesMsg::Formats(reply) => {
                if let Some(formats) = self.request.answer(reply) {
                    self.formats = formats;
                }
            }
            ImagesMsg::Saved => self.saving = false,
            ImagesMsg::NotStarted => self.not_started = true,
            ImagesMsg::Built {
                format,
                host,
                file,
                efi,
            } => {
                self.not_started = false;
                self.last = Some(LastImage {
                    format,
                    host,
                    built: Some(BuiltImage { file, efi }),
                });
            }
            ImagesMsg::Failed { format, host } => {
                self.not_started = false;
                self.last = Some(LastImage {
                    format,
                    host,
                    built: None,
                });
            }
        }
    }

    fn built(&self) -> Option<&BuiltImage> {
        self.last.as_ref()?.built.as_ref()
    }

    fn require_built(&self) -> Option<&BuiltImage> {
        let built = self.built();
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
    qproperty!("host", Read = host, Notify = state_changed);
    qproperty!("failed", Read = failed, Notify = state_changed);
    qproperty!("not_started", Read = not_started, Notify = state_changed);

    pub fn formats(&self) -> Value {
        json!(self.formats)
    }

    pub fn error(&self) -> String {
        self.request.error()
    }

    pub const fn loading(&self) -> bool {
        self.request.is_running()
    }

    pub const fn saving(&self) -> bool {
        self.saving
    }

    pub fn file(&self) -> String {
        self.built()
            .map(|built| built.file.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    pub fn format(&self) -> String {
        self.last
            .as_ref()
            .map(|last| last.format.clone())
            .unwrap_or_default()
    }

    pub fn host(&self) -> String {
        self.last
            .as_ref()
            .map(|last| last.host.clone())
            .unwrap_or_default()
    }

    pub fn failed(&self) -> bool {
        self.last.as_ref().is_some_and(|last| last.built.is_none())
    }

    pub const fn not_started(&self) -> bool {
        self.not_started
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
        self.formats.clear();
        let host = Some(host).filter(|host| !host.is_empty());
        self.request
            .ask((), images::load_image_formats(&self.hub, host));
        self.state_changed();
    }

    #[qslot]
    pub fn save(&mut self, destination: String) {
        let Some(built) = self.require_built() else {
            return;
        };

        images::save_image(&self.hub, built.file.clone(), PathBuf::from(destination));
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
    pub fn start(&mut self) {
        if let Some(built) = self.require_built() {
            images::start_image(&self.hub, built.file.clone(), built.efi);
            self.not_started = false;
            self.state_changed();
        }
    }
}
