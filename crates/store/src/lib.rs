//! No persistent search index: a scored match over precomputed haystacks is fast enough for ~25k entries.

mod error;
mod options;
mod packages;
mod plain;
mod raw;
mod search;
mod tree;
mod values;

#[cfg(test)]
mod tests;

pub use drakeflake_render::{OptionName, PackageAttr};
pub use error::ParseError;
pub use options::{NamespaceCount, OptionDecl, OptionIndex};
pub use packages::{Package, PackageIndex};
pub use plain::plain_text;
pub use raw::validate_object;
pub use search::{Haystacks, rank};
pub use tree::{OptionText, OptionTree, TreeNode, TreeShape};
pub use values::ValueSnapshot;
