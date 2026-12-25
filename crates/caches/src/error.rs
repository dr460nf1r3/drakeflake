use core::fmt;

use drakeflake_request::RequestError;

#[derive(Debug)]
pub enum CacheError {
    Address,
    Key,
    Name,
    Request(RequestError),
    Status(u16),
    NoCache,
    NotFound,
    BadAnswer(serde_json::Error),
}

impl fmt::Display for CacheError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Address => f.write_str("This is not an https:// address of a cache."),
            Self::Key => f.write_str(
                "This is not a public key of a cache. It is a name, a colon and 44 characters that end in =.",
            ),
            Self::Name => f.write_str(
                "This is neither an https:// address nor the name of a cache on Cachix.",
            ),
            Self::Request(RequestError::Run(error)) => error.fmt(f),
            Self::Request(error) => write!(f, "The cache does not answer: {error}"),
            Self::Status(code) => write!(f, "The server answers with HTTP status {code}."),
            Self::NoCache => f.write_str("The server answers, but not as a binary cache."),
            Self::NotFound => {
                f.write_str("Cachix knows no public cache of this name with a valid key.")
            }
            Self::BadAnswer(source) => write!(f, "Cannot read the answer of Cachix: {source}"),
        }
    }
}

impl core::error::Error for CacheError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Request(error) => Some(error),
            Self::BadAnswer(source) => Some(source),
            Self::Address
            | Self::Key
            | Self::Name
            | Self::Status(_)
            | Self::NoCache
            | Self::NotFound => None,
        }
    }
}

impl From<RequestError> for CacheError {
    fn from(error: RequestError) -> Self {
        Self::Request(error)
    }
}
