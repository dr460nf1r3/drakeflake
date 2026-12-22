use core::fmt;

use drakeflake_store::ParseError;

#[derive(Debug)]
pub(super) enum MergeError {
    NotCached(String),
    NotAnObject {
        what: &'static str,
        source: serde_json::Error,
    },
    Snapshot(ParseError),
    Write {
        name: String,
        source: std::io::Error,
    },
}

impl fmt::Display for MergeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotCached(name) => write!(f, "{name} is not cached"),
            Self::NotAnObject { what, source } => {
                write!(f, "the {what} values are not a JSON object: {source}")
            }
            Self::Snapshot(error) => write!(f, "{error:#}"),
            Self::Write { name, source } => write!(f, "cannot cache {name}: {source}"),
        }
    }
}
