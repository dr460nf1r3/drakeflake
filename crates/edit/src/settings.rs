use core::ops::Range;
use std::collections::BTreeSet;

use drakeflake_render::OptionName;
use rnix::ast;
use rowan::ast::AstNode as _;

use crate::error::EditError;
use crate::lines::{comment_length, range_of, whole_line};
use crate::scope::has_comments;
use crate::sites::{CONFIG, Reach, called, dotted, names_of, only_site, parsed};

const PLAIN_NAMES: [&str; 8] = [
    "true",
    "false",
    "null",
    "lib",
    "pkgs",
    "mkDefault",
    "mkForce",
    "mkOverride",
];

/// What happens to the comment next to a setting that is taken out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Remark {
    Goes,
    /// It is on the line above.
    Stays,
}

/// The one place where a file sets an option, under no condition and to a value that depends on nothing else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    pub name: OptionName,
    pub start: usize,
    pub remark: Option<Remark>,
}

/// Names of a set that is no option are among them, since only an evaluation can tell.
pub fn plain_settings(text: &str) -> Result<Vec<Setting>, EditError> {
    let root = parsed(text)?;

    let mut settings: Vec<Setting> = option_names(&root)
        .into_iter()
        .filter_map(|name| setting(text, &root, name))
        .collect();

    settings.sort_by_key(|setting| setting.start);
    Ok(settings)
}

/// With names that turn out to be no option.
pub fn option_names(root: &ast::Root) -> BTreeSet<OptionName> {
    root.syntax()
        .descendants()
        .filter_map(ast::AttrpathValue::cast)
        .filter_map(|binding| full_name(&binding))
        .collect()
}

fn setting(text: &str, root: &ast::Root, name: OptionName) -> Option<Setting> {
    let (site, step) = only_site(root, &name).ok()?;
    let binding = step.binding.syntax();

    if site.reach != Reach::Always || has_comments(binding) || !is_plain(&step.binding.value()?) {
        return None;
    }

    let range = range_of(binding);

    Some(Setting {
        name,
        start: range.start,
        remark: remark(text, &range),
    })
}

fn remark(text: &str, range: &Range<usize>) -> Option<Remark> {
    let behind = text.get(range.end..range.end + comment_length(text, range.end))?;

    if !behind.trim().is_empty() && whole_line(text, range.clone()) != *range {
        return Some(Remark::Goes);
    }

    let above = text.get(..range.start)?.split('\n').rev().nth(1)?.trim();
    (above.starts_with('#') || above.ends_with("*/")).then_some(Remark::Stays)
}

fn full_name(binding: &ast::AttrpathValue) -> Option<OptionName> {
    let mut parts: Vec<Vec<String>> = binding
        .syntax()
        .ancestors()
        .filter_map(ast::AttrpathValue::cast)
        .map(|outer| names_of(&outer))
        .collect::<Option<_>>()?;

    parts.reverse();
    let mut parts = parts.concat();

    if parts.first().is_some_and(|first| first == CONFIG) {
        parts.remove(0);
    }

    (!parts.is_empty()).then(|| dotted(&parts).into())
}

fn is_plain(value: &ast::Expr) -> bool {
    value.syntax().descendants().all(|node| {
        if let Some(call) = ast::Apply::cast(node.clone()) {
            return matches!(
                called(&call).as_deref(),
                Some("mkDefault" | "mkForce" | "mkOverride")
            );
        }

        let is_name = node
            .parent()
            .is_some_and(|parent| ast::Attrpath::can_cast(parent.kind()));

        match ast::Ident::cast(node.clone()) {
            Some(ident) if !is_name => {
                PLAIN_NAMES.contains(&ident.syntax().text().to_string().as_str())
            }
            Some(_) => true,
            None => !ast::IfElse::can_cast(node.kind()),
        }
    })
}

#[cfg(test)]
mod tests;
