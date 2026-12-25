//! Changes to Nix files that keep everything around the change as it is written.

mod definition;
mod entry;
mod error;
mod expression;
mod insert;
mod lines;
mod list;
mod literal;
mod overwrite;
mod references;
mod remove;
mod rename;
mod replace;
mod scope;
mod settings;
mod sites;

pub use definition::{Definition, Wrapper, comments, definition};
pub use entry::{count_in_entry, remove_entry, set_in_entry};
pub use error::EditError;
pub use expression::{rewrite, stands_alone, written};
pub use insert::insert;
pub use lines::{indentation, insert_after, range_of, whole_line};
pub use list::{Removed, add_package, remove_package};
pub use overwrite::{Around, overwrite};
pub use references::uses;
pub use remove::remove;
pub use rename::rename;
pub use replace::{current, replace};
pub use settings::{Remark, Setting, plain_settings};
pub use sites::{dotted, entries, name_in, set_of};
