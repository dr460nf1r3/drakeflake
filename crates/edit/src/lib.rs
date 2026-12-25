//! Changes to Nix files that keep everything around the change as it is written.

mod error;
mod insert;
mod lines;
mod literal;
mod rename;
mod replace;
mod scope;
mod sites;

pub use error::EditError;
pub use insert::insert;
pub use lines::{indentation, insert_after, range_of, whole_line};
pub use rename::rename;
pub use replace::{current, replace};
pub use sites::{dotted, entries, name_in, set_of};
