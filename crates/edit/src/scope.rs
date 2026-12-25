use drakeflake_validate::attr_name;
use rnix::ast;
use rowan::ast::AstNode as _;

use crate::error::EditError;
use crate::lines::{Edit, indentation};

pub const PKGS: &str = "pkgs";
pub const ARGUMENTS: [&str; 3] = ["config", "lib", PKGS];

/// Adds the module arguments that `value` uses to the function around `at`.
pub fn provide(text: &str, at: &rnix::SyntaxNode, value: &str) -> Result<Vec<Edit>, EditError> {
    let used = names(value);
    let reads = |name: &str| used.iter().any(|other| other == name);

    // A `lib` of the file is as good as the argument, but `pkgs` can be another nixpkgs.
    if reads(PKGS) && binder(at, PKGS).is_some_and(|from| !ast::Lambda::can_cast(from.kind())) {
        return Err(EditError::Hidden(PKGS.to_owned()));
    }

    let missing: Vec<&'static str> = ARGUMENTS
        .into_iter()
        .filter(|name| reads(name))
        .filter(|name| !in_scope(at, name))
        .collect();

    let Some(first) = missing.first() else {
        return Ok(Vec::new());
    };

    let mut functions = at.ancestors().filter_map(ast::Lambda::cast);
    let function = functions.next();

    // A submodule is not given `pkgs`.
    if missing.contains(&PKGS) && functions.next().is_some() {
        return Err(EditError::NotInScope(PKGS));
    }

    let dots = function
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

pub fn names(value: &str) -> Vec<String> {
    idents(&rnix::Root::parse(value).syntax())
        .map(|ident| ident.syntax().text().to_string())
        .collect()
}

pub fn idents(node: &rnix::SyntaxNode) -> impl Iterator<Item = ast::Ident> {
    node.descendants()
        .filter_map(ast::Ident::cast)
        .filter(|ident| {
            ident
                .syntax()
                .parent()
                .is_none_or(|parent| !ast::Attrpath::can_cast(parent.kind()))
        })
}

pub fn in_scope(at: &rnix::SyntaxNode, name: &str) -> bool {
    binder(at, name).is_some()
}

/// The `let`, `rec` or function that `name` comes from.
pub fn binder(at: &rnix::SyntaxNode, name: &str) -> Option<rnix::SyntaxNode> {
    binders(at, name).next()
}

/// The functions, `let` and `rec` around `at` that bind `name`, the innermost first.
pub fn binders(at: &rnix::SyntaxNode, name: &str) -> impl Iterator<Item = rnix::SyntaxNode> {
    at.ancestors().filter(move |node| {
        if let Some(let_in) = ast::LetIn::cast(node.clone()) {
            return binds(&let_in, name);
        }

        if let Some(set) = ast::AttrSet::cast(node.clone()) {
            return set.rec_token().is_some() && binds(&set, name);
        }

        ast::Lambda::cast(node.clone())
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

/// Whether another setting of a `rec` set reads `binding` by its name.
pub fn is_read(binding: &ast::AttrpathValue) -> bool {
    let node = binding.syntax();

    let Some(set) = node.parent().and_then(ast::AttrSet::cast) else {
        return false;
    };

    let Some(name) = binding
        .attrpath()
        .and_then(|path| path.attrs().next())
        .and_then(|first| attr_name(&first))
    else {
        return false;
    };

    set.rec_token().is_some()
        && idents(set.syntax())
            .filter(|ident| ident.syntax().text() == name.as_str())
            .filter(|ident| {
                !node
                    .text_range()
                    .contains_range(ident.syntax().text_range())
            })
            .any(|ident| binder(ident.syntax(), &name).is_some_and(|from| from == *set.syntax()))
}

/// Whether a new `name` in a `rec` set would change what other settings of it read.
pub fn captures(set: &ast::AttrSet, name: &str) -> bool {
    let inside =
        |node: &rnix::SyntaxNode| set.syntax().text_range().contains_range(node.text_range());

    set.rec_token().is_some()
        && idents(set.syntax())
            .filter(|ident| ident.syntax().text() == name)
            .any(|ident| !binder(ident.syntax(), name).is_some_and(|from| inside(&from)))
}

pub fn has_comments(node: &rnix::SyntaxNode) -> bool {
    node.descendants_with_tokens()
        .any(|element| element.kind() == rnix::SyntaxKind::TOKEN_COMMENT)
}
