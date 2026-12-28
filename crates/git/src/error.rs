use drakeflake_exec::{Captured, ExecError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("The folder is in no git repository.")]
    NoRepository,
    /// Git distrusts a repository of another user. Holds its answer.
    #[error("Git does not read this repository, because its files belong to another user.")]
    Refused(Captured),
    #[error("{0}")]
    Run(#[source] ExecError),
    /// Any other answer, which must not be taken for no repository.
    #[error("Git could not read the repository: {}", .0.stderr().trim())]
    Git(Captured),
}
