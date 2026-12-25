//! Requests to the network. Callers keep the address and the meaning of the answer.

mod curl;
mod error;
mod git;
mod token;

pub use curl::{Answer, Detail, Request, statuses};
pub use error::RequestError;
pub use git::{Reference, fetch, references};
pub use token::Token;
