use core::fmt;

#[derive(Debug)]
pub enum ParseError {
    Json {
        what: &'static str,
        source: serde_json::Error,
    },
    NotAnObject(&'static str),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json { what, source } => write!(f, "{what} is not valid JSON: {source}"),
            Self::NotAnObject(what) => write!(f, "{what} is not a JSON object"),
        }
    }
}

impl core::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Json { what: _, source } => Some(source),
            Self::NotAnObject(_) => None,
        }
    }
}
