//! Qt Quick's dialogs use the platform dialog only in a `QApplication`.
//! This app runs a `QGuiApplication`.

#[cfg(target_os = "linux")]
mod dbus;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{Hub, SetupMsg};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick {
    Folder,
    OpenFile,
    SaveFile(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    not(any(target_os = "linux", test)),
    expect(dead_code, reason = "only the Linux portal gives an answer")
)]
pub enum Choice {
    Chosen(PathBuf),
    Cancelled,
    Unavailable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picked {
    pub purpose: String,
    pub outcome: Choice,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickRequest {
    pub purpose: String,
    pub title: String,
    pub pick: Pick,
    pub start: PathBuf,
}

pub fn pick(owner: &Arc<Hub>, request: PickRequest) {
    owner.spawn_background("portal", move |hub, _| {
        let PickRequest {
            purpose,
            title,
            pick,
            start,
        } = request;

        let outcome = choose(&title, &pick, &start);

        log::debug!("chooser {purpose}: {outcome:?}");
        hub.mail
            .setup
            .post(SetupMsg::Picked(Picked { purpose, outcome }));
    });
}

#[cfg(target_os = "linux")]
fn choose(title: &str, pick: &Pick, start: &Path) -> Choice {
    match dbus::choose(title, pick, start) {
        Ok(Some(path)) => Choice::Chosen(path),
        Ok(None) => Choice::Cancelled,
        Err(error) => {
            log::warn!("file chooser portal unavailable: {error}");
            Choice::Unavailable(error.to_string())
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn choose(_title: &str, _pick: &Pick, _start: &Path) -> Choice {
    log::debug!("no file chooser portal here, using the native dialog");
    Choice::Unavailable("no portal on macOS".to_owned())
}
