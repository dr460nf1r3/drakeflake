use drakeflake_render::OptionName;
use rowan::ast::AstNode as _;

use crate::definition::find;
use crate::error::EditError;
use crate::references::{has_config_of_the_file, uses};
use crate::replace::put;
use crate::sites::parsed;

/// What happens to a `lib.mkForce` and the like around the old value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Around {
    Kept,
    Replaced,
}

/// Unlike `replace`, the old value can be an expression.
pub fn overwrite(
    text: &str,
    option: &OptionName,
    value: &str,
    around: Around,
) -> Result<String, EditError> {
    let root = parsed(text)?;
    let found = find(&root, option)?;

    if uses(value, "config") && !has_config_of_the_file(found.whole.syntax()) {
        return Err(EditError::OtherConfig);
    }

    let old = match around {
        Around::Kept => found.value,
        Around::Replaced => found.whole,
    };

    put(text, &old, value)
}

#[cfg(test)]
mod tests;
