use drakeflake_render::OptionName;
use rnix::ast::HasEntry as _;

use crate::error::EditError;
use crate::insert::insert;
use crate::lines::apply;
use crate::rename::{cut, emptied};
use crate::replace::replace;
use crate::sites::{Kind, Reach, parsed, set_of, sites};

/// Sets each option next to what the file sets in `entry` already.
///
/// An error comes with the option that caused it.
pub fn set_in_entry(
    text: &str,
    entry: &OptionName,
    values: &[(OptionName, String)],
) -> Result<String, (OptionName, EditError)> {
    let mut text = text.to_owned();

    for (option, value) in values {
        text = set_one(&text, entry, option, value).map_err(|error| (option.clone(), error))?;
    }

    Ok(text)
}

fn set_one(
    text: &str,
    entry: &OptionName,
    option: &OptionName,
    value: &str,
) -> Result<String, EditError> {
    let root = parsed(text)?;

    if !sites(&root, option).is_empty() {
        return replace(text, option, value);
    }

    // Outside of a condition, the new option would keep the entry when the condition is false.
    match sites(&root, entry).iter().map(|site| site.reach).min() {
        None => return Err(EditError::NotFound),
        Some(Reach::Conditional) => return Err(EditError::Condition),
        Some(Reach::Computed) => return Err(EditError::Computed),
        Some(Reach::Always) => {}
    }

    let inserted = insert(text, option, value);

    // The option is not set, so what is in the way is an expression around it.
    if let Err(EditError::AlreadySet(_)) = inserted {
        Err(EditError::Computed)
    } else {
        inserted
    }
}

/// Takes out every binding of `entry`, and the sets around them that would hold nothing.
pub fn remove_entry(text: &str, entry: &OptionName) -> Result<String, EditError> {
    let mut text = without_one(text, entry)?.ok_or(EditError::NotFound)?;

    while let Some(next) = without_one(&text, entry)? {
        text = next;
    }

    Ok(text)
}

fn without_one(text: &str, entry: &OptionName) -> Result<Option<String>, EditError> {
    let found = sites(&parsed(text)?, entry);

    for site in &found {
        match (site.reach, site.kind) {
            (Reach::Computed, _) => return Err(EditError::Computed),
            (Reach::Conditional, _) => return Err(EditError::Condition),
            (Reach::Always, Kind::Inherited) => return Err(EditError::Inherited),
            (Reach::Always, Kind::Whole | Kind::Part) => {}
        }
    }

    let Some(site) = found.first() else {
        return Ok(None);
    };

    let gone = emptied(text, &site.steps)?;
    apply(text, vec![(cut(text, gone), String::new())]).map(Some)
}

/// How many options the file sets in `entry`.
#[must_use = "only reads the text"]
pub fn count_in_entry(text: &str, entry: &OptionName) -> usize {
    let Ok(root) = parsed(text) else {
        return 0;
    };

    let found = sites(&root, entry);

    let counts = found.iter().map(|site| match site.kind {
        Kind::Whole => site
            .steps
            .last()
            .and_then(|step| set_of(&step.binding))
            .map_or(1, |set| set.entries().count()),
        Kind::Part | Kind::Inherited => 1,
    });

    counts.sum()
}

#[cfg(test)]
mod tests;
