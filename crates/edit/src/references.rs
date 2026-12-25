use rnix::ast;
use rowan::ast::AstNode as _;

use crate::error::EditError;
use crate::scope::{ARGUMENTS, binder, names};

/// Names that Nix itself defines, next to those that start with `__`.
const GLOBALS: [&str; 22] = [
    "abort",
    "baseNameOf",
    "break",
    "builtins",
    "derivation",
    "derivationStrict",
    "dirOf",
    "false",
    "fetchGit",
    "fetchMercurial",
    "fetchTarball",
    "fetchTree",
    "fromTOML",
    "import",
    "isNull",
    "map",
    "null",
    "placeholder",
    "removeAttrs",
    "throw",
    "toString",
    "true",
];

#[must_use = "only reads the expression"]
pub fn uses(expression: &str, name: &str) -> bool {
    names(expression).iter().any(|other| other == name)
}

/// Whether the value works in any module, with nothing but `config`, `lib` and `pkgs`.
pub fn check_portable(value: &rnix::SyntaxNode) -> Result<(), EditError> {
    for ident in value.descendants().filter_map(ast::Ident::cast) {
        let Some(at) = place_of_use(&ident) else {
            continue;
        };

        let name = ident.syntax().text().to_string();

        let known = match binder(&at, &name) {
            Some(node) if value.text_range().contains_range(node.text_range()) => true,
            Some(node) => ARGUMENTS.contains(&name.as_str()) && is_module(&node),
            None => {
                GLOBALS.contains(&name.as_str())
                    || name.starts_with("__")
                    || is_below_with(&at, value)
            }
        };

        if !known {
            return Err(EditError::Needs(name));
        }
    }

    Ok(())
}

/// A module inside of another one, such as one of Home Manager, has a `config` of its own.
pub fn has_config_of_the_file(at: &rnix::SyntaxNode) -> bool {
    binder(at, "config")
        .or_else(|| at.ancestors().find(is_function))
        .is_none_or(|node| is_module(&node))
}

fn is_module(node: &rnix::SyntaxNode) -> bool {
    is_function(node) && !node.ancestors().skip(1).any(|outer| is_function(&outer))
}

fn is_function(node: &rnix::SyntaxNode) -> bool {
    ast::Lambda::can_cast(node.kind())
}

fn is_below_with(at: &rnix::SyntaxNode, value: &rnix::SyntaxNode) -> bool {
    at.ancestors()
        .take_while(|node| value.text_range().contains_range(node.text_range()))
        .any(|node| ast::With::can_cast(node.kind()))
}

/// Where Nix looks the name up. `None` for a name that is no variable, or that is defined there.
fn place_of_use(ident: &ast::Ident) -> Option<rnix::SyntaxNode> {
    let node = ident.syntax();
    let parent = node.parent()?;

    if let Some(inherit) = ast::Inherit::cast(parent.clone()) {
        // The set around it has the name too, but from here.
        return match inherit.from() {
            Some(_) => None,
            None => parent.parent()?.parent(),
        };
    }

    let defines = ast::Attrpath::can_cast(parent.kind())
        || ast::IdentParam::can_cast(parent.kind())
        || ast::PatBind::can_cast(parent.kind())
        || ast::PatEntry::cast(parent)
            .and_then(|entry| entry.ident())
            .is_some_and(|name| name.syntax() == node);

    (!defines).then(|| node.clone())
}

#[cfg(test)]
mod tests;
