use drakeflake_render::{NixValue, render_string};
use rnix::ast::{self, AstToken as _, InterpolPart, LiteralKind, UnaryOpKind};
use rowan::ast::AstNode as _;

/// The value of a boolean, number, null, string, path or a list of those. `None` for anything that is computed.
///
/// A path is kept as it is written.
fn literal(text: &str) -> Option<NixValue> {
    value_of(&rnix::Root::parse(text).ok().ok()?.expr()?)
}

pub fn value_of(expr: &ast::Expr) -> Option<NixValue> {
    match expr {
        ast::Expr::Paren(paren) => value_of(&paren.expr()?),
        ast::Expr::Ident(ident) => match ident.syntax().text().to_string().as_str() {
            "true" => Some(NixValue::Bool(true)),
            "false" => Some(NixValue::Bool(false)),
            "null" => Some(NixValue::Null),
            _ => None,
        },
        ast::Expr::Literal(literal) => match literal.kind() {
            LiteralKind::Integer(number) => number.value().ok().map(NixValue::Int),
            LiteralKind::Float(number) => number.value().ok().map(NixValue::Float),
            LiteralKind::Uri(uri) => Some(NixValue::Str(uri.syntax().text().to_owned())),
        },
        ast::Expr::UnaryOp(op) if op.operator() == Some(UnaryOpKind::Negate) => {
            negated(&value_of(&op.expr()?)?)
        }
        // Nix reads the line ending of such a file as `\n`.
        ast::Expr::Str(string) if string.syntax().text().contains_char('\r') => None,
        ast::Expr::Str(string) => match string.normalized_parts().as_slice() {
            [] => Some(NixValue::Str(String::new())),
            [InterpolPart::Literal(text)] => Some(NixValue::Str(text.clone())),
            _ => None,
        },
        ast::Expr::List(list) => list
            .items()
            .map(|item| value_of(&item))
            .collect::<Option<Vec<_>>>()
            .map(NixValue::List),
        ast::Expr::PathAbs(_)
        | ast::Expr::PathRel(_)
        | ast::Expr::PathHome(_)
        | ast::Expr::PathSearch(_) => {
            let computed = expr
                .syntax()
                .descendants()
                .any(|node| ast::Interpol::can_cast(node.kind()));

            (!computed).then(|| NixValue::Raw(expr.syntax().text().to_string()))
        }
        ast::Expr::UnaryOp(_)
        | ast::Expr::Apply(_)
        | ast::Expr::Assert(_)
        | ast::Expr::Error(_)
        | ast::Expr::IfElse(_)
        | ast::Expr::Select(_)
        | ast::Expr::Lambda(_)
        | ast::Expr::LegacyLet(_)
        | ast::Expr::LetIn(_)
        | ast::Expr::BinOp(_)
        | ast::Expr::Root(_)
        | ast::Expr::AttrSet(_)
        | ast::Expr::With(_)
        | ast::Expr::HasAttr(_)
        | ast::Expr::CurPos(_) => None,
    }
}

fn negated(value: &NixValue) -> Option<NixValue> {
    match value {
        NixValue::Int(number) => number.checked_neg().map(NixValue::Int),
        NixValue::Float(number) => Some(NixValue::Float(-number)),
        NixValue::Bool(_)
        | NixValue::Str(_)
        | NixValue::List(_)
        | NixValue::Attrs(_)
        | NixValue::Null
        | NixValue::Raw(_) => None,
    }
}

/// Text with several lines as a person writes it. Anything else stays as it is.
pub fn laid_out(value: &str, indentation: &str) -> String {
    let Some(NixValue::Str(text)) = literal(value) else {
        return value.to_owned();
    };

    let lines: Vec<&str> = text.split('\n').collect();

    if lines.len() < 2 {
        return value.to_owned();
    }

    let mut out = String::from("''");

    for line in &lines {
        out.push('\n');

        if !line.is_empty() {
            out.push_str(indentation);
            out.push_str("  ");
            out.push_str(&line.replace("''", "'''").replace("${", "''${"));
        }
    }

    // The indentation of the last line is not part of the text.
    if text.ends_with('\n') {
        out.push_str(indentation);
    }

    out.push_str("''");

    // Nix strips the common indentation, which the lines may have of their own.
    if literal(&out) == Some(NixValue::Str(text.clone())) {
        out
    } else {
        render_string(&text)
    }
}
