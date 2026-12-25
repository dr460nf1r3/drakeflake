use drakeflake_render::OptionName;
use drakeflake_validate::{attr_name, parse_expression};
use rnix::SyntaxKind::TOKEN_COMMENT;
use rnix::ast;
use rowan::ast::AstNode as _;

use crate::error::EditError;
use crate::lines::{apply, line_indentation, range_of};
use crate::scope::{ARGUMENTS, binder, idents, in_scope};
use crate::sites::{Reach, only_site, parsed};

const CONSTANTS: [&str; 4] = ["true", "false", "null", "builtins"];

/// The whole value of `option`, as the file has it.
pub fn written(text: &str, option: &OptionName) -> Result<String, EditError> {
    Ok(value(text, option)?.0.syntax().text().to_string())
}

/// `new` takes the place of the whole value, exactly as it is.
pub fn rewrite(text: &str, option: &OptionName, new: &str) -> Result<String, EditError> {
    let (old, _) = value(text, option)?;
    let range = range_of(old.syntax());
    let mut new = parse_expression(new).ok().ok_or(EditError::Broken)?;

    // The semicolon would become part of the comment.
    if ends_in_comment(&new) {
        new.push('\n');
        new.push_str(line_indentation(text, range.start));
    }

    apply(text, vec![(range, new)])
}

/// Whether `new` has the same value outside of the file, where only the module arguments exist.
#[must_use = "only reads the texts"]
pub fn stands_alone(text: &str, option: &OptionName, new: &str) -> bool {
    let Ok((old, Reach::Always)) = value(text, option) else {
        return false;
    };

    let place = old.syntax();
    let root = rnix::Root::parse(new).syntax();

    let depends = root.descendants().any(|node| {
        ast::PathRel::can_cast(node.kind())
            // A property such as `lib.mkIf` is no value of the type.
            || ast::Attr::cast(node)
                .and_then(|attr| attr_name(&attr))
                .is_some_and(|name| name.starts_with("mk"))
    });

    let inside_with = place
        .ancestors()
        .any(|node| ast::With::can_cast(node.kind()));

    !depends
        && idents(&root).all(|ident| {
            let name = ident.syntax().text().to_string();

            if in_scope(ident.syntax(), &name) {
                return true;
            }

            binder(place, &name).map_or_else(
                || !inside_with || CONSTANTS.contains(&name.as_str()),
                |from| ARGUMENTS.contains(&name.as_str()) && ast::Lambda::can_cast(from.kind()),
            )
        })
}

fn ends_in_comment(expression: &str) -> bool {
    rnix::Root::parse(expression)
        .syntax()
        .last_token()
        .is_some_and(|last| last.kind() == TOKEN_COMMENT && last.text().starts_with('#'))
}

fn value(text: &str, option: &OptionName) -> Result<(ast::Expr, Reach), EditError> {
    let (site, step) = only_site(&parsed(text)?, option)?;
    let value = step.binding.value().ok_or(EditError::NotFound)?;
    Ok((value, site.reach))
}

#[cfg(test)]
mod tests;
