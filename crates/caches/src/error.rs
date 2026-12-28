use drakeflake_request::RequestError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CacheError {
    #[error("This is not an https:// address of a cache.")]
    Address,
    #[error(
        "This is not a public key of a cache. It is a name, a colon and 44 characters that end in =."
    )]
    Key,
    #[error("This is neither an https:// address nor the name of a cache on Cachix.")]
    Name,
    #[error("{}", request_text(.0))]
    Request(#[from] RequestError),
    #[error("The server answers with HTTP status {0}.")]
    Status(u16),
    #[error("The server answers, but not as a binary cache.")]
    NoCache,
    #[error("Cachix knows no public cache of this name with a valid key.")]
    NotFound,
    #[error("Cannot read the answer of Cachix: {0}")]
    BadAnswer(#[source] serde_json::Error),
}

fn request_text(error: &RequestError) -> String {
    match error {
        RequestError::Run(cause) => cause.to_string(),
        RequestError::Failed(_) | RequestError::TooLarge(_) => {
            format!("The cache does not answer: {error}")
        }
    }
}
