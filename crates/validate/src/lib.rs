//! Nothing here panics on any input.

mod error;
mod expression;
mod input;
mod option_type;
mod paths;
mod search;
mod source;
mod value;

pub use drakeflake_render::wrap_expression;
pub use error::{ExpressionError, InputError, Position};
pub use expression::parse_expression;
pub use input::{items_of, parse_input, parse_package};
pub use option_type::{Editor, OptionType, ValueShape, value_shape};
pub use paths::{has_relative_path, paths_from, relative_path};
pub use search::{HitKind, SourceHit, search_source};
pub use source::{Site, attr_name, definition_sites, import_paths, site_at};
pub use value::{ERROR_KEY, display_value, json_to_nix, value_to_input};

#[cfg(test)]
mod tests;
