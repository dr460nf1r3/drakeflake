use drakeflake_render::{NixValue, OptionName};
use rnix::ast;
use rowan::ast::AstNode as _;

use crate::error::EditError;
use crate::literal::value_of;
use crate::references::check_portable;
use crate::scope::has_comments;
use crate::sites::{Reach, called, only_site, parsed};

/// The function of the module system around a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wrapper {
    None,
    Default,
    Force,
    Before,
    After,
    Override(i64),
}

/// A setting as it can stand in another file.
#[derive(Debug, Clone, PartialEq)]
pub struct Definition {
    pub wrapper: Wrapper,
    pub expression: String,
    /// `None` for anything that is computed.
    pub value: Option<NixValue>,
}

pub struct Found {
    /// With its wrapper.
    pub whole: ast::Expr,
    pub wrapper: Wrapper,
    pub value: ast::Expr,
}

/// Refuses a value that means something else outside of this file.
pub fn definition(text: &str, option: &OptionName) -> Result<Definition, EditError> {
    let root = parsed(text)?;
    let found = find(&root, option)?;
    check_portable(found.value.syntax())?;

    Ok(Definition {
        wrapper: found.wrapper,
        expression: found.value.syntax().text().to_string(),
        value: value_of(&found.value),
    })
}

pub fn find(root: &ast::Root, option: &OptionName) -> Result<Found, EditError> {
    let (site, step) = only_site(root, option)?;

    if site.reach == Reach::Conditional {
        return Err(EditError::Condition);
    }

    let binding = step.binding.syntax();

    if has_comments(binding) {
        return Err(EditError::Comments);
    }

    let set_has_priority = binding
        .ancestors()
        .filter_map(ast::Apply::cast)
        .any(|call| called(&call).is_some_and(|name| name != "mkMerge"));

    if set_has_priority {
        return Err(EditError::Priority);
    }

    let whole = step.binding.value().ok_or(EditError::NotFound)?;
    let (wrapper, value) = unwrapped(&whole)?;

    Ok(Found {
        whole,
        wrapper,
        value,
    })
}

fn unwrapped(whole: &ast::Expr) -> Result<(Wrapper, ast::Expr), EditError> {
    let expr = without_parens(whole.clone())?;

    if let ast::Expr::IfElse(_) = &expr {
        return Err(EditError::Condition);
    }

    let ast::Expr::Apply(call) = &expr else {
        return Ok((Wrapper::None, expr));
    };

    let wrapper = match called(call).as_deref() {
        Some("mkDefault") => Wrapper::Default,
        Some("mkForce") => Wrapper::Force,
        Some("mkBefore") => Wrapper::Before,
        Some("mkAfter") => Wrapper::After,
        Some("mkOverride") => Wrapper::Override(priority_of(call).ok_or(EditError::Priority)?),
        Some("mkIf") => return Err(EditError::Condition),
        Some("mkMerge") => return Err(EditError::Several),
        Some("mkOrder" | "mkOptionDefault" | "mkImageMediaOverride" | "mkVMOverride") => {
            return Err(EditError::Priority);
        }
        Some(_) | None => return Ok((Wrapper::None, expr)),
    };

    let (inner, value) = unwrapped(&call.argument().ok_or(EditError::Expression)?)?;

    if inner == Wrapper::None {
        Ok((wrapper, value))
    } else {
        Err(EditError::Priority)
    }
}

fn priority_of(call: &ast::Apply) -> Option<i64> {
    let ast::Expr::Apply(inner) = call.lambda()? else {
        return None;
    };

    match value_of(&inner.argument()?)? {
        NixValue::Int(priority) => Some(priority),
        NixValue::Bool(_)
        | NixValue::Float(_)
        | NixValue::Str(_)
        | NixValue::List(_)
        | NixValue::Attrs(_)
        | NixValue::Null
        | NixValue::Raw(_) => None,
    }
}

fn without_parens(expr: ast::Expr) -> Result<ast::Expr, EditError> {
    if let ast::Expr::Paren(paren) = &expr {
        without_parens(paren.expr().ok_or(EditError::Expression)?)
    } else {
        Ok(expr)
    }
}

/// How many comments the text has.
#[must_use = "only reads the text"]
pub fn comments(text: &str) -> usize {
    rnix::Root::parse(text)
        .syntax()
        .descendants_with_tokens()
        .filter(|element| element.kind() == rnix::SyntaxKind::TOKEN_COMMENT)
        .count()
}

#[cfg(test)]
mod tests;
