use core::fmt;

use drakeflake_exec::ExecError;
use drakeflake_flake::LockError;

use crate::repo::Repo;
use crate::store::StoreError;

#[derive(Debug)]
pub enum PullsError {
    NotLocal,
    NoState(drakeflake_fs::DirsError),
    Lock(LockError),
    Store(StoreError),
    Github(GithubError),
    NotAnInput(Repo),
    AlreadyTracked,
}

#[derive(Debug)]
pub enum GithubError {
    Run(ExecError),
    /// `curl` or `git` failed. Holds the last line it printed.
    Unreachable(String),
    /// Seconds since the epoch when GitHub answers again, if it said so.
    LimitReached(Option<i64>),
    NotFound,
    /// One of the two commits of a comparison is gone.
    CommitsGone,
    /// Only with a token.
    TokenRefused,
    /// The repository has another name now, and the answer points there.
    Moved,
    Status(u16),
    BadAnswer(String),
}

impl GithubError {
    #[must_use = "only inspects the error"]
    pub const fn is_cancelled(&self) -> bool {
        match self {
            Self::Run(error) => error.is_cancelled(),
            Self::Unreachable(_)
            | Self::LimitReached(_)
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
            Self::Run(_) | Self::Unreachable(_) | Self::LimitReached(_) | Self::TokenRefused => {
                true
            }
            Self::NotFound
            | Self::CommitsGone
            | Self::Moved
            | Self::Status(_)
            | Self::BadAnswer(_) => false,
        }
    }
}

impl fmt::Display for GithubError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Run(error) => error.fmt(f),
            Self::Unreachable(line) => write!(f, "GitHub cannot be reached: {line}"),
            Self::LimitReached(_) => f.write_str("GitHub's request limit is reached."),
            Self::NotFound => f.write_str("GitHub does not know this pull request."),
            Self::CommitsGone => {
                f.write_str("GitHub no longer has the commits to compare. Update the flake input.")
            }
            Self::TokenRefused => f.write_str(
                "GitHub refuses the token of the GitHub CLI. Log in again with gh auth login.",
            ),
            Self::Moved => f.write_str(
                "The repository has a new name on GitHub. Change the address of the flake input.",
            ),
            Self::Status(code) => write!(f, "GitHub answered with the error {code}."),
            Self::BadAnswer(reason) => write!(f, "GitHub's answer cannot be read: {reason}"),
        }
    }
}

impl core::error::Error for GithubError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Run(error) => Some(error),
            Self::Unreachable(_)
            | Self::LimitReached(_)
            | Self::NotFound
            | Self::CommitsGone
            | Self::TokenRefused
            | Self::Moved
            | Self::Status(_)
            | Self::BadAnswer(_) => None,
        }
    }
}

impl From<ExecError> for GithubError {
    fn from(error: ExecError) -> Self {
        Self::Run(error)
    }
}

impl PullsError {
    #[must_use = "only inspects the error"]
    pub const fn is_cancelled(&self) -> bool {
        matches!(self, Self::Github(error) if error.is_cancelled())
    }
}

impl fmt::Display for PullsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotLocal => f.write_str("No local flake is loaded yet."),
            Self::NoState(error) => write!(f, "There is no folder for the list: {error}"),
            Self::Lock(error) => error.fmt(f),
            Self::Store(error) => error.fmt(f),
            Self::Github(error) => error.fmt(f),
            Self::NotAnInput(repo) => write!(f, "No input of this flake locks {repo}."),
            Self::AlreadyTracked => f.write_str("This pull request is already in the list."),
        }
    }
}

impl core::error::Error for PullsError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::NoState(error) => Some(error),
            Self::Lock(error) => Some(error),
            Self::Store(error) => Some(error),
            Self::Github(error) => Some(error),
            Self::NotLocal | Self::NotAnInput(_) | Self::AlreadyTracked => None,
        }
    }
}
