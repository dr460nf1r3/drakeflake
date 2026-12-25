use core::ops::Range;

use drakeflake_render::{OptionName, split_option_name};
use rnix::ast::HasEntry as _;
use rowan::ast::AstNode as _;

use crate::error::EditError;
use crate::insert::room_for;
use crate::lines::{addition, apply, comment_length, indentation, range_of, whole_line};
use crate::scope::is_read;
use crate::sites::{CONFIG, Step, dotted, entries, names_of, only_site, parsed, sites};

/// The value stays as it is, so it can be any expression.
pub fn rename(text: &str, from: &OptionName, to: &OptionName) -> Result<String, EditError> {
    let root = parsed(text)?;
    let (site, own) = only_site(&root, from)?;

    if !sites(&root, to).is_empty() {
        return Err(EditError::AlreadySet(to.to_string()));
    }

    let name = split_option_name(to.as_str());

    let (depth, shared) = site
        .steps
        .iter()
        .enumerate()
        .rfind(|(_, step)| name.len() > step.path.len() && name.starts_with(&step.path))
        .ok_or(EditError::NoSharedSet)?;

    let mut written = name.get(shared.path.len()..).unwrap_or_default().to_vec();

    if below_config(shared) {
        written.insert(0, CONFIG.to_owned());
    }

    let attrpath = own.binding.attrpath().ok_or(EditError::NotFound)?;
    let attrpath = range_of(attrpath.syntax());
    let binding = range_of(own.binding.syntax());

    let gone = emptied(text, site.steps.get(depth..).unwrap_or_default())?;

    let replaces = gone.binding.syntax() == shared.binding.syntax();
    room_for(&shared.set, &written, replaces.then_some(&shared.binding))?;

    if own.binding.syntax() == shared.binding.syntax() {
        return apply(text, vec![(attrpath, dotted(&written))]);
    }

    let rest = text.get(attrpath.end..binding.end).unwrap_or_default();
    let statement = format!("{}{rest}", dotted(&written));

    let comment = text
        .get(binding.end..binding.end + comment_length(text, binding.end))
        .unwrap_or_default()
        .trim_end();

    let neighbour = range_of(shared.binding.syntax());

    // The rest of a shared line would become part of the comment.
    if !comment.is_empty() && !ends_line(text, &neighbour) {
        return Err(EditError::NoSharedSet);
    }

    let statement = format!("{statement}{comment}");

    if replaces {
        return apply(text, vec![(neighbour, statement)]);
    }

    let (at, new) = addition(text, &neighbour, &statement);
    apply(text, vec![(at..at, new), (cut(text, gone), String::new())])
}

fn ends_line(text: &str, binding: &Range<usize>) -> bool {
    let behind = text
        .get(binding.end..)
        .and_then(|rest| rest.split('\n').next())
        .unwrap_or_default()
        .trim_start();

    indentation(text, binding.start).is_some() && (behind.is_empty() || behind.starts_with('#'))
}

fn below_config(step: &Step) -> bool {
    step.path.is_empty()
        && step
            .binding
            .attrpath()
            .and_then(|path| path.attrs().next())
            .is_some_and(|first| first.syntax().text() == CONFIG)
}

/// The outermost step whose binding would hold nothing after the last one is gone.
pub fn emptied<'a>(text: &str, steps: &'a [Step]) -> Result<&'a Step, EditError> {
    let mut gone = steps.last().ok_or(EditError::NotFound)?;

    for step in steps.iter().rev().skip(1) {
        let holds_more = gone.set.entries().count() > 1 || keeps_comments(text, gone);

        if holds_more || entries(&step.set).is_empty() {
            break;
        }

        gone = step;
    }

    if is_read(&gone.binding) {
        let name = names_of(&gone.binding).unwrap_or_default();
        return Err(EditError::Read(dotted(name.get(..1).unwrap_or_default())));
    }

    Ok(gone)
}

fn keeps_comments(text: &str, gone: &Step) -> bool {
    let cut = cut(text, gone);

    gone.set.syntax().descendants_with_tokens().any(|element| {
        element.kind() == rnix::SyntaxKind::TOKEN_COMMENT
            && !cut.contains(&usize::from(element.text_range().start()))
    })
}

pub fn cut(text: &str, step: &Step) -> Range<usize> {
    let binding = range_of(step.binding.syntax());
    let range = whole_line(text, binding.clone());

    if range != binding {
        return range;
    }

    let before = text.get(..binding.start).unwrap_or_default();
    let spaces = before.len() - before.trim_end_matches(' ').len();
    binding.start - spaces..binding.end
}

#[cfg(test)]
mod tests;
