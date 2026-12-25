use std::borrow::Cow;

use rnix::ast;
use rowan::ast::AstNode as _;

/// The text of an expression that is one `./` or `../` path and nothing else.
#[must_use = "only reads the expression"]
pub fn relative_path(expression: &str) -> Option<&str> {
    let text = expression.trim();
    let is_relative = text.starts_with("./") || text.starts_with("../");
    let parsed = rnix::Root::parse(text).tree().expr()?;

    let is_path = matches!(&parsed, ast::Expr::PathRel(path) if path.syntax().text() == text);

    (is_relative && is_path && !text.contains("${")).then_some(text)
}

/// Whether the value depends on the folder of the file it stands in.
#[must_use = "only reads the expression"]
pub fn has_relative_path(expression: &str) -> bool {
    rnix::Root::parse(expression)
        .tree()
        .syntax()
        .descendants()
        .any(|node| ast::PathRel::can_cast(node.kind()))
}

/// The expression for a file from whose folder `leading` leads to the one its paths start in.
#[must_use = "only builds the text"]
pub fn paths_from<'a>(expression: &'a str, leading: &str) -> Cow<'a, str> {
    if leading.is_empty() {
        return Cow::Borrowed(expression);
    }

    let starts = rnix::Root::parse(expression)
        .tree()
        .syntax()
        .descendants()
        .filter(|node| ast::PathRel::can_cast(node.kind()))
        .map(|node| usize::from(node.text_range().start()));

    let mut moved = String::new();
    let mut rest = 0;

    for start in starts {
        moved.push_str(expression.get(rest..start).unwrap_or_default());
        moved.push_str(leading);

        let here = expression
            .get(start..)
            .is_some_and(|path| path.starts_with("./"));

        rest = if here { start + "./".len() } else { start };
    }

    if rest == 0 && moved.is_empty() {
        return Cow::Borrowed(expression);
    }

    moved.push_str(expression.get(rest..).unwrap_or_default());
    Cow::Owned(moved)
}

#[cfg(test)]
mod tests;
