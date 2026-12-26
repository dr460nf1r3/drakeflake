//! Questions to the git repository of a flake. Nothing here changes it.

mod checkout;
mod commits;
mod error;
mod repository;
mod undo;

pub use checkout::{Checkout, Distance, Head, Upstream};
pub use commits::{Commits, Revision};
pub use error::RepositoryError;
pub use repository::{FileState, Repository, file_state};
pub use undo::Uncommitted;
