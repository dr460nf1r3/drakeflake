use core::fmt;

#[derive(Debug)]
pub enum PortalError {
    NoBus(Box<zbus::Error>),
    NoUniqueName,
    Watch {
        path: String,
        source: Box<zbus::Error>,
    },
    NoChooser(Box<zbus::Error>),
    Call {
        method: &'static str,
        source: Box<zbus::Error>,
    },
    Closed,
    Answer(Box<zbus::Error>),
    Uris(Box<zbus::zvariant::Error>),
    Failed(u32),
    NoFile,
    NotLocal(String),
}

impl fmt::Display for PortalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoBus(error) => write!(f, "no session bus: {error}"),
            Self::NoUniqueName => f.write_str("no unique bus name"),
            Self::Watch { path, source } => write!(f, "cannot watch {path}: {source}"),
            Self::NoChooser(error) => write!(f, "no file chooser portal: {error}"),
            Self::Call { method, source } => write!(f, "{method} failed: {source}"),
            Self::Closed => f.write_str("the portal closed the request"),
            Self::Answer(error) => write!(f, "unexpected portal answer: {error}"),
            Self::Uris(error) => write!(f, "unexpected portal answer: {error}"),
            Self::Failed(code) => write!(f, "the chooser failed (code {code})"),
            Self::NoFile => f.write_str("the portal answered without a file"),
            Self::NotLocal(uri) => write!(f, "not a local file: {uri}"),
        }
    }
}

impl core::error::Error for PortalError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NoBus(error) | Self::NoChooser(error) | Self::Answer(error) => {
                Some(error.as_ref())
            }
            Self::Watch { source, path: _ } | Self::Call { source, method: _ } => {
                Some(source.as_ref())
            }
            Self::Uris(error) => Some(error.as_ref()),
            Self::NoUniqueName
            | Self::Closed
            | Self::Failed(_)
            | Self::NoFile
            | Self::NotLocal(_) => None,
        }
    }
}
