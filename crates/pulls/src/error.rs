use drakeflake_flake::LockError;
use drakeflake_request::RequestError;
use thiserror::Error;

use crate::repo::Repo;
use crate::store::StoreError;

#[derive(Debug, Error)]
pub enum PullsError {
    #[error("No local flake is loaded yet.")]
    NotLocal,
    #[error("There is no folder for the list: {0}")]
    NoState(#[source] drakeflake_fs::DirsError),
    #[error("{0}")]
    Lock(#[source] LockError),
    #[error("{0}")]
    Store(#[source] StoreError),
    #[error("{0}")]
    Github(#[source] GithubError),
    #[error("No input of this flake locks {0}.")]
    NotAnInput(Repo),
    #[error("This pull request is already in the list.")]
    AlreadyTracked,
}

#[derive(Debug, Error)]
pub enum GithubError {
    #[error("{}", request_text(.0))]
    Request(#[from] RequestError),
    /// Seconds since the epoch when GitHub answers again, if it said so.
    #[error("GitHub's request limit is reached.")]
    LimitReached(Option<i64>),
    #[error("GitHub does not know this pull request.")]
    NotFound,
    /// One of the two commits of a comparison is gone.
    #[error("GitHub no longer has the commits to compare. Update the flake input.")]
    CommitsGone,
    /// Only with a token.
    #[error("GitHub refuses the token of the GitHub CLI. Log in again with gh auth login.")]
    TokenRefused,
    /// The repository has another name now, and the answer points there.
    #[error("The repository has a new name on GitHub. Change the address of the flake input.")]
    Moved,
    #[error("GitHub answered with the error {0}.")]
    Status(u16),
    #[error("GitHub's answer cannot be read: {0}")]
    BadAnswer(String),
}

impl GithubError {
    #[must_use = "only inspects the error"]
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::Request(error) => error.is_cancelled(),
            Self::LimitReached(_)
            | Self::NotFound
            | Self::CommitsGone
            | Self::TokenRefused
            | Self::Moved
            | Self::Status(_)
            | Self::BadAnswer(_) => false,
        }
    }

    /// The next request would fail the same way, so a round of checks stops here.
    #[must_use = "only inspects the error"]
    pub const fn ends_round(&self) -> bool {
        match self {
            Self::Request(_) | Self::LimitReached(_) | Self::TokenRefused => true,
            Self::NotFound
            | Self::CommitsGone
            | Self::Moved
            | Self::Status(_)
            | Self::BadAnswer(_) => false,
        }
    }
}

fn request_text(error: &RequestError) -> String {
    match error {
        RequestError::Run(cause) => cause.to_string(),
        RequestError::Failed(_) | RequestError::TooLarge(_) => {
            format!("GitHub cannot be reached: {error}")
        }
    }
}
