//! What the names in a file stand for. Those of a `let`, a function or a `rec` win over every `with`.

use drakeflake_validate::attr_name;
use rnix::{SyntaxNode, ast};
use rowan::ast::AstNode as _;

pub fn is_bound(node: &SyntaxNode, name: &str) -> bool {
    node.ancestors().any(|scope| binds(&scope, name))
}

/// Where the function starts whose argument `name` is. `None` when nothing or something else binds
/// the name, or when it is bound again further inside.
pub fn argument_of(node: &SyntaxNode, name: &str) -> Option<usize> {
    let mut scopes = node.ancestors().filter(|scope| binds(scope, name));

    match (scopes.next(), scopes.next()) {
        (Some(only), None) if ast::Lambda::can_cast(only.kind()) => {
            Some(only.text_range().start().into())
        }
        (Some(_) | None, _) => None,
    }
}

fn binds(scope: &SyntaxNode, name: &str) -> bool {
    if let Some(lambda) = ast::Lambda::cast(scope.clone()) {
        return lambda.param().is_some_and(|param| takes(&param, name));
    }

    if let Some(set) = ast::AttrSet::cast(scope.clone()) {
        return set.rec_token().is_some() && declares(&set, name);
    }

    ast::LetIn::cast(scope.clone()).is_some_and(|scope| declares(&scope, name))
        || ast::LegacyLet::cast(scope.clone()).is_some_and(|scope| declares(&scope, name))
}

fn takes(param: &ast::Param, name: &str) -> bool {
    let is_name = |ident: Option<ast::Ident>| ident.is_some_and(|it| it.syntax().text() == name);

    match param {
        ast::Param::IdentParam(param) => is_name(param.ident()),
        ast::Param::Pattern(pattern) => {
            is_name(pattern.pat_bind().and_then(|bind| bind.ident()))
                || pattern.pat_entries().any(|entry| is_name(entry.ident()))
        }
    }
}

fn declares(scope: &impl ast::HasEntry, name: &str) -> bool {
    let is_name = |attr: ast::Attr| attr_name(&attr).is_some_and(|it| it == name);

    scope.entries().any(|entry| match entry {
        ast::Entry::Inherit(inherit) => inherit.attrs().any(is_name),
        ast::Entry::AttrpathValue(binding) => binding
            .attrpath()
            .and_then(|path| path.attrs().next())
            .is_some_and(is_name),
    })
}
