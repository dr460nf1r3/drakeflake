use drakeflake_render::{OptionName, split_option_name};
use rnix::ast::{self, HasEntry as _};
use rowan::ast::AstNode as _;

use crate::error::EditError;
use crate::lines::{Edit, addition, apply, indentation, line_indentation, range_of};
use crate::literal::laid_out;
use crate::scope::{captures, provide};
use crate::sites::{CONFIG, dotted, entries, inherited, names_of, parsed, set_of, sites};

/// Only for a module whose settings are one plain set, at the top or below `config`.
pub fn insert(text: &str, option: &OptionName, value: &str) -> Result<String, EditError> {
    let root = parsed(text)?;
    let (mut set, mut name) = settings(&root, split_option_name(option.as_str()))?;

    if !sites(&root, option).is_empty() {
        return Err(EditError::AlreadySet(option.to_string()));
    }

    while let Some((inner, rest)) = room_for(&set, &name, None)? {
        set = inner;
        name = rest;
    }

    let mut edits = provide(text, set.syntax(), value)?;
    edits.push(statement(text, &set, &name, value)?);
    apply(text, edits)
}

/// The set of the settings, and `name` as it is written there.
fn settings(
    root: &ast::Root,
    mut name: Vec<String>,
) -> Result<(ast::AttrSet, Vec<String>), EditError> {
    let top = body(root.expr()).ok_or(EditError::Shape)?;
    let names = entries(&top);

    let whole = names.iter().find(|(path, _)| path.as_slice() == [CONFIG]);

    if let Some((_, binding)) = whole {
        let set = set_of(binding).ok_or(EditError::ComputedSettings)?;
        return Ok((set, name));
    }

    if inherited(&top).any(|each| each == CONFIG) {
        return Err(EditError::ComputedSettings);
    }

    // Next to these Nix refuses settings at the top.
    let apart = names
        .iter()
        .filter_map(|(path, _)| path.first())
        .cloned()
        .chain(inherited(&top))
        .any(|each| each == CONFIG || each == "options");

    if apart {
        name.insert(0, CONFIG.to_owned());
    }

    Ok((top, name))
}

fn body(expr: Option<ast::Expr>) -> Option<ast::AttrSet> {
    let mut expr = expr?;

    if let ast::Expr::Lambda(lambda) = &expr {
        let ast::Param::Pattern(_) = lambda.param()? else {
            return None;
        };

        expr = lambda.body()?;
    }

    loop {
        expr = if let ast::Expr::AttrSet(set) = &expr {
            return Some(set.clone());
        } else if let ast::Expr::Paren(paren) = &expr {
            paren.expr()?
        } else if let ast::Expr::LetIn(let_in) = &expr {
            let_in.body()?
        } else if let ast::Expr::With(with) = &expr {
            with.body()?
        } else {
            return None;
        };
    }
}

/// The plain set that already holds the start of `name`, with the rest of it.
///
/// `gone` is a binding that the same change takes away.
pub fn room_for(
    set: &ast::AttrSet,
    name: &[String],
    gone: Option<&ast::AttrpathValue>,
) -> Result<Option<(ast::AttrSet, Vec<String>)>, EditError> {
    let taken = |path: &[String]| Err(EditError::AlreadySet(dotted(path)));

    if let Some(first) = name.first()
        && inherited(set).any(|each| each == *first)
    {
        return taken(core::slice::from_ref(first));
    }

    if let Some(first) = name.first()
        && captures(set, first)
    {
        return Err(EditError::Read(first.clone()));
    }

    let mut inner = None;

    for (path, binding) in entries(set) {
        if gone.is_some_and(|gone| gone.syntax() == binding.syntax()) {
            continue;
        }

        if path.starts_with(name) {
            return taken(&path);
        }

        if let Some(rest) = name.strip_prefix(path.as_slice()) {
            match set_of(&binding) {
                Some(found) => inner = Some((found, rest.to_vec())),
                None => return taken(&path),
            }
        }
    }

    Ok(inner)
}

fn statement(
    text: &str,
    set: &ast::AttrSet,
    name: &[String],
    value: &str,
) -> Result<Edit, EditError> {
    let written =
        |indentation: &str| format!("{} = {};", dotted(name), laid_out(value, indentation));

    let shared = |path: Option<Vec<String>>| {
        path.map_or(0, |path| {
            path.iter()
                .zip(name)
                .take_while(|(own, new)| own == new)
                .count()
        })
    };

    let neighbour = set.entries().max_by_key(|entry| match entry {
        ast::Entry::AttrpathValue(binding) => shared(names_of(binding)),
        ast::Entry::Inherit(_) => 0,
    });

    if let Some(neighbour) = neighbour {
        let range = range_of(neighbour.syntax());
        let inner = line_indentation(text, range.start);
        let (at, new) = addition(text, &range, &written(inner));
        return Ok((at..at, new));
    }

    let open = set.l_curly_token().ok_or(EditError::Shape)?.text_range();
    let close = set.r_curly_token().ok_or(EditError::Shape)?.text_range();
    let (open, close) = (usize::from(open.end()), usize::from(close.start()));
    let outer = line_indentation(text, open);
    let inner = format!("{outer}  ");

    // Comments in the set stay above the setting.
    let start = if indentation(text, close).is_some() {
        text.get(..close).unwrap_or_default().trim_end().len()
    } else {
        open
    };

    if start != open
        || text
            .get(open..close)
            .is_some_and(|between| between.trim().is_empty())
    {
        Ok((
            start..close,
            format!("\n{inner}{}\n{outer}", written(&inner)),
        ))
    } else {
        Err(EditError::Shape)
    }
}

#[cfg(test)]
mod tests;
