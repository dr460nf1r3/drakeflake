use drakeflake_render::{NixValue, OptionName};
use rnix::ast;
use rowan::ast::AstNode as _;

use crate::error::EditError;
use crate::lines::{apply, line_indentation, range_of};
use crate::literal::{laid_out, value_of};
use crate::scope::{has_comments, provide};
use crate::sites::{Reach, called, only_site, parsed};

/// The plain value that the file sets `option` to.
pub fn current(text: &str, option: &OptionName) -> Result<NixValue, EditError> {
    find(&parsed(text)?, option).map(|(_, value)| value)
}

/// `value` takes the place of the old one, inside of a `lib.mkDefault`, `lib.mkForce` or `lib.mkOverride`.
pub fn replace(text: &str, option: &OptionName, value: &str) -> Result<String, EditError> {
    let root = parsed(text)?;
    let (old, _) = find(&root, option)?;
    put(text, &old, value)
}

pub fn put(text: &str, old: &ast::Expr, value: &str) -> Result<String, EditError> {
    let range = range_of(old.syntax());
    let indentation = line_indentation(text, range.start);

    let spread = matches!(old, ast::Expr::List(_)) && old.syntax().text().contains_char('\n');

    let new = if spread {
        one_per_line(value, indentation)
    } else {
        laid_out(value, indentation)
    };

    let argument = old
        .syntax()
        .parent()
        .is_some_and(|parent| ast::Apply::can_cast(parent.kind()));

    let new = if argument && !is_argument(&new) {
        format!("({new})")
    } else {
        new
    };

    let sticks = argument
        && text.get(..range.start).is_some_and(|before| {
            !before.ends_with(|last: char| last.is_whitespace() || last == '(')
        });

    let new = if sticks { format!(" {new}") } else { new };

    let mut edits = provide(text, old.syntax(), value)?;
    edits.push((range, new));
    apply(text, edits)
}

/// Whether a function takes all of `value` without parentheses around it.
fn is_argument(value: &str) -> bool {
    rnix::Root::parse(value).tree().expr().is_some_and(|expr| {
        !matches!(
            expr,
            ast::Expr::Apply(_)
                | ast::Expr::Assert(_)
                | ast::Expr::BinOp(_)
                | ast::Expr::HasAttr(_)
                | ast::Expr::IfElse(_)
                | ast::Expr::Lambda(_)
                | ast::Expr::LetIn(_)
                | ast::Expr::UnaryOp(_)
                | ast::Expr::With(_)
        )
    })
}

fn find(root: &ast::Root, option: &OptionName) -> Result<(ast::Expr, NixValue), EditError> {
    let (site, step) = only_site(root, option)?;

    if site.reach == Reach::Conditional {
        return Err(EditError::Condition);
    }

    let expr = unwrapped(step.binding.value().ok_or(EditError::NotFound)?)?;
    let value = value_of(&expr).ok_or(EditError::Expression)?;

    if has_comments(expr.syntax()) {
        return Err(EditError::Comments);
    }

    Ok((expr, value))
}

fn unwrapped(expr: ast::Expr) -> Result<ast::Expr, EditError> {
    if let ast::Expr::Paren(paren) = &expr {
        return unwrapped(paren.expr().ok_or(EditError::Expression)?);
    }

    if let ast::Expr::IfElse(_) = &expr {
        return Err(EditError::Condition);
    }

    let ast::Expr::Apply(call) = &expr else {
        return Ok(expr);
    };

    match called(call).as_deref() {
        Some("mkDefault" | "mkForce" | "mkOverride") => {
            unwrapped(call.argument().ok_or(EditError::Expression)?)
        }
        Some("mkIf") => Err(EditError::Condition),
        Some(_) | None => Err(EditError::Expression),
    }
}

fn one_per_line(value: &str, indentation: &str) -> String {
    let Some(ast::Expr::List(list)) = rnix::Root::parse(value).tree().expr() else {
        return value.to_owned();
    };

    let items: Vec<String> = list
        .items()
        .map(|item| format!("{indentation}  {}\n", item.syntax().text()))
        .collect();

    if items.is_empty() {
        value.to_owned()
    } else {
        format!("[\n{}{indentation}]", items.concat())
    }
}

#[cfg(test)]
mod tests;
