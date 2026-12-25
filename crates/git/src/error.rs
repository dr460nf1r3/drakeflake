use core::fmt;

use drakeflake_exec::{Captured, ExecError};

#[derive(Debug)]
pub enum RepositoryError {
    NoRepository,
    /// Git distrusts a repository of another user. Holds its answer.
    Refused(Captured),
    Run(ExecError),
    /// Any other answer, which must not be taken for no repository.
    Git(Captured),
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRepository => f.write_str("The folder is in no git repository."),
            Self::Refused(_) => f.write_str(
                "Git does not read this repository, because its files belong to another user.",
            ),
            Self::Run(error) => error.fmt(f),
            Self::Git(answer) => write!(
                f,
                "Git could not read the repository: {}",
                answer.stderr().trim()
            ),
        }
    }
}

impl core::error::Error for RepositoryError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Run(error) => Some(error),
            Self::NoRepository | Self::Refused(_) | Self::Git(_) => None,
        }
    }
}
