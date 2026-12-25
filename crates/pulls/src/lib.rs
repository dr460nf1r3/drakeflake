//! Follows pull requests of the flake's GitHub inputs from open to the running system.

mod board;
mod check;
mod error;
mod github;
mod login;
mod repo;
mod route;
mod sources;
mod store;
mod tracked;

pub use board::Board;
pub use check::{Checked, Closed};
pub use drakeflake_state::Commit;
pub use error::{GithubError, PullsError};
pub use github::Github;
pub use login::Login;
pub use repo::{BadReference, PullReference, Repo};
pub use route::{Facts, Follows, Note, Route, Step, Target};
pub use sources::Sources;
pub use store::{Loaded, Store, StoreError};
pub use tracked::{Answer, Arrival, PullState, Tracked};
