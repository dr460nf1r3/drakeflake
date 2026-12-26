//! Changes to Nix files that keep everything around the change as it is written.

mod definition;
mod entry;
mod error;
mod expression;
mod insert;
mod lines;
mod list;
mod listing;
mod literal;
mod module;
mod overwrite;
mod references;
mod remove;
mod rename;
mod replace;
mod scope;
mod settings;
mod shell;
mod sites;

pub use definition::{Definition, Wrapper, comments};
pub use error::EditError;
pub use lines::{indentation, insert_after, range_of, whole_line};
pub use list::Removed;
pub use listing::{ListedPackage, listed_packages};
pub use module::{ImportedBy, Module};
pub use overwrite::Around;
pub use settings::{Remark, Setting, plain_settings};
pub use shell::{add_to_shell, remove_from_shell, shell_packages};
pub use sites::{dotted, entries, set_of};
