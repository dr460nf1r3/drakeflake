use thiserror::Error;

#[derive(Debug, Error)]
pub enum PortalError {
    #[error("no session bus: {0}")]
    NoBus(#[source] Box<zbus::Error>),
    #[error("no unique bus name")]
    NoUniqueName,
    #[error("cannot watch {path}: {source}")]
    Watch {
        path: String,
        source: Box<zbus::Error>,
    },
    #[error("no file chooser portal: {0}")]
    NoChooser(#[source] Box<zbus::Error>),
    #[error("{method} failed: {source}")]
    Call {
        method: &'static str,
        source: Box<zbus::Error>,
    },
    #[error("the portal closed the request")]
    Closed,
    #[error("unexpected portal answer: {0}")]
    Answer(#[source] Box<zbus::Error>),
    #[error("the chooser failed (code {0})")]
    Failed(u32),
    #[error("the portal answered without a file")]
    NoFile,
    #[error("not a local file: {0}")]
    NotLocal(String),
}
