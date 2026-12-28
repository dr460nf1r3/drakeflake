use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("{what} is not valid JSON: {source}")]
    Json {
        what: &'static str,
        source: serde_json::Error,
    },
    #[error("{0} is not a JSON object")]
    NotAnObject(&'static str),
}
