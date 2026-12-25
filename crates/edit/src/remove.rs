use drakeflake_render::OptionName;

use crate::error::EditError;
use crate::lines::apply;
use crate::rename::{cut, emptied};
use crate::sites::{only_site, parsed};

/// Takes out the binding, and the sets around it that would hold nothing.
pub fn remove(text: &str, option: &OptionName) -> Result<String, EditError> {
    let root = parsed(text)?;
    let (site, _) = only_site(&root, option)?;
    let gone = emptied(text, &site.steps)?;

    apply(text, vec![(cut(text, gone), String::new())])
}

#[cfg(test)]
mod tests;
