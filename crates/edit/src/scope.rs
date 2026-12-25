use drakeflake_validate::attr_name;
use rnix::ast;
use rowan::ast::AstNode as _;

use crate::error::EditError;
use crate::lines::{Edit, indentation};

const ARGUMENTS: [&str; 3] = ["config", "lib", "pkgs"];

/// Adds the module arguments that `value` uses to the function around `at`.
pub fn provide(text: &str, at: &rnix::SyntaxNode, value: &str) -> Result<Vec<Edit>, EditError> {
    let used = names(value);

    let missing: Vec<&'static str> = ARGUMENTS
        .into_iter()
        .filter(|name| used.iter().any(|other| other == name))
        .filter(|name| !in_scope(at, name))
        .collect();

    let Some(first) = missing.first() else {
        return Ok(Vec::new());
    };

    let dots = at
        .ancestors()
        .find_map(ast::Lambda::cast)
        .and_then(|lambda| pattern(&lambda))
        .and_then(|pattern| pattern.ellipsis_token())
        .ok_or(EditError::NotInScope(first))?;

    let start = usize::from(dots.text_range().start());

    let behind = indentation(text, start).map_or_else(
        || ", ".to_owned(),
        |indentation| format!(",\n{indentation}"),
    );

    let added = missing.iter().map(|name| format!("{name}{behind}"));
    Ok(vec![(start..start, added.collect())])
}

fn pattern(lambda: &ast::Lambda) -> Option<ast::Pattern> {
    match lambda.param()? {
        ast::Param::Pattern(pattern) => Some(pattern),
        ast::Param::IdentParam(_) => None,
    }
}

fn names(value: &str) -> Vec<String> {
    rnix::Root::parse(value)
        .syntax()
        .descendants()
        .filter_map(ast::Ident::cast)
        .filter(|ident| {
            ident
                .syntax()
                .parent()
                .is_none_or(|parent| !ast::Attrpath::can_cast(parent.kind()))
        })
        .map(|ident| ident.syntax().text().to_string())
        .collect()
}

fn in_scope(at: &rnix::SyntaxNode, name: &str) -> bool {
    at.ancestors().any(|node| {
        if let Some(let_in) = ast::LetIn::cast(node.clone()) {
            return binds(&let_in, name);
        }

        if let Some(set) = ast::AttrSet::cast(node.clone()) {
            return set.rec_token().is_some() && binds(&set, name);
        }

        ast::Lambda::cast(node)
            .and_then(|lambda| lambda.param())
            .is_some_and(|param| takes(&param, name))
    })
}

fn takes(param: &ast::Param, name: &str) -> bool {
    let is_name =
        |ident: Option<ast::Ident>| ident.is_some_and(|ident| ident.syntax().text() == name);

    match param {
        ast::Param::IdentParam(param) => is_name(param.ident()),
        ast::Param::Pattern(pattern) => {
            is_name(pattern.pat_bind().and_then(|bind| bind.ident()))
                || pattern.pat_entries().any(|entry| is_name(entry.ident()))
        }
    }
}

fn binds(node: &impl ast::HasEntry, name: &str) -> bool {
    let inherited = node.inherits().flat_map(|inherit| inherit.attrs());
    let bound = node
        .attrpath_values()
        .filter_map(|binding| binding.attrpath()?.attrs().next());

    inherited
        .chain(bound)
        .any(|attr| attr_name(&attr).is_some_and(|other| other == name))
}

pub fn has_comments(node: &rnix::SyntaxNode) -> bool {
    node.descendants_with_tokens()
        .any(|element| element.kind() == rnix::SyntaxKind::TOKEN_COMMENT)
}
