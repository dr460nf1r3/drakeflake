//! What the source of a package tells about its arguments. Nix only says whether an argument has a default.

use std::collections::BTreeMap;

use drakeflake_render::NixValue;
use rnix::{SyntaxElement, SyntaxKind, SyntaxNode, ast};
use rowan::ast::AstNode as _;

/// Functions of `lib` that take a condition and what it adds.
const CONDITIONALS: [&str; 5] = [
    "optional",
    "optionals",
    "optionalAttrs",
    "optionalString",
    "mkIf",
];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Formal {
    pub default: Option<String>,
    /// The default when it is a plain value.
    pub literal: Option<NixValue>,
    /// The comment above it or behind it.
    pub note: String,
}

#[derive(Debug, Default)]
pub struct Source {
    /// Each argument by its name and line, since a file can hold several functions.
    formals: BTreeMap<(String, usize), Formal>,
    /// What the source only uses when an argument is on.
    uses: Vec<(String, Vec<String>)>,
    choices: BTreeMap<String, Vec<String>>,
}

impl Source {
    #[must_use = "only reads the text"]
    pub fn read(text: &str) -> Self {
        let mut source = Self::default();
        let root = rnix::Root::parse(text).syntax();

        for node in root.descendants() {
            if let Some(entry) = ast::PatEntry::cast(node.clone())
                && let Some(name) = entry.ident().map(|ident| ident.syntax().text().to_string())
            {
                let line = line_at(text, usize::from(node.text_range().start()));
                source.formals.insert((name, line), formal(&entry));
            }

            if let Some(apply) = ast::Apply::cast(node) {
                source.read_call(&apply);
            }
        }

        source
    }

    #[must_use = "only reads the source"]
    pub fn formal(&self, name: &str, line: usize) -> Option<&Formal> {
        self.formals.get(&(name.to_owned(), line))
    }

    pub fn used_with(&self, switch: &str) -> impl Iterator<Item = &str> {
        self.uses
            .iter()
            .filter(move |(name, _)| name == switch)
            .flat_map(|(_, used)| used.iter().map(String::as_str))
    }

    #[must_use = "only reads the source"]
    pub fn choices(&self, name: &str) -> &[String] {
        self.choices.get(name).map_or(&[], Vec::as_slice)
    }

    fn read_call(&mut self, apply: &ast::Apply) {
        let Some(ast::Expr::Apply(inner)) = apply.lambda() else {
            return;
        };

        let (Some(function), Some(ast::Expr::Ident(name)), Some(last)) =
            (inner.lambda(), inner.argument(), apply.argument())
        else {
            return;
        };

        let name = name.syntax().text().to_string();

        if is_one_of(&function, &CONDITIONALS) {
            self.uses.push((name, identifiers(last.syntax())));
        } else if compares(&function)
            && let ast::Expr::List(list) = last
        {
            let texts = list.items().filter_map(|item| match literal(&item) {
                Some(NixValue::Str(text)) => Some(text),
                _ => None,
            });

            self.choices.entry(name).or_default().extend(texts);
        } else {
            // Any other call.
        }
    }
}

/// `elem value list` or `assertOneOf "name" value list`.
fn compares(function: &ast::Expr) -> bool {
    if let ast::Expr::Apply(named) = function {
        named
            .lambda()
            .is_some_and(|inner| is_one_of(&inner, &["assertOneOf"]))
    } else {
        is_one_of(function, &["elem"])
    }
}

fn is_one_of(function: &ast::Expr, names: &[&str]) -> bool {
    let text = function.syntax().text().to_string();
    names.contains(&text.rsplit('.').next().unwrap_or(&text))
}

fn identifiers(node: &SyntaxNode) -> Vec<String> {
    node.descendants()
        .filter(|inner| inner.kind() == SyntaxKind::NODE_IDENT)
        .map(|inner| inner.text().to_string())
        .collect()
}

fn formal(entry: &ast::PatEntry) -> Formal {
    let default = entry.default();

    Formal {
        literal: default.as_ref().and_then(literal),
        default: default.map(|default| default.syntax().text().to_string()),
        note: note(entry.syntax()),
    }
}

fn literal(expr: &ast::Expr) -> Option<NixValue> {
    let text = expr.syntax().text().to_string();

    if let ast::Expr::Ident(_) = expr {
        return match text.as_str() {
            "true" => Some(NixValue::Bool(true)),
            "false" => Some(NixValue::Bool(false)),
            "null" => Some(NixValue::Null),
            _ => None,
        };
    }

    if let ast::Expr::Str(quoted) = expr {
        return match quoted.normalized_parts().as_slice() {
            [] => Some(NixValue::Str(String::new())),
            [ast::InterpolPart::Literal(plain)] => Some(NixValue::Str(plain.clone())),
            _ => None,
        };
    }

    if let ast::Expr::List(list) = expr {
        let items = list.items().map(|item| literal(&item));
        return items.collect::<Option<Vec<_>>>().map(NixValue::List);
    }

    if let ast::Expr::Literal(_) = expr {
        return text.parse().ok().map(NixValue::Int);
    }

    None
}

fn note(entry: &SyntaxNode) -> String {
    let behind = entry
        .siblings_with_tokens(rowan::Direction::Next)
        .skip(1)
        .take_while(|part| {
            part.kind() == SyntaxKind::TOKEN_COMMENT
                || (part.kind() != SyntaxKind::NODE_PAT_ENTRY && !part.to_string().contains('\n'))
        })
        .find_map(comment);

    if let Some(text) = behind {
        return text;
    }

    let mut lines: Vec<String> = Vec::new();
    let mut above = None;

    for part in entry.siblings_with_tokens(rowan::Direction::Prev).skip(1) {
        let breaks = part.to_string().matches('\n').count();

        if let Some(text) = comment(part) {
            above = Some(text);
        } else if breaks > 0 {
            // Without a line break in front of it, the comment belongs to the argument before.
            lines.extend(above.take());

            if breaks > 1 {
                break;
            }
        } else {
            break;
        }
    }

    lines.reverse();
    lines.join(" ")
}

fn comment(part: SyntaxElement) -> Option<String> {
    let token = part.into_token()?;

    (token.kind() == SyntaxKind::TOKEN_COMMENT).then(|| {
        token
            .text()
            .trim_start_matches("/*")
            .trim_end_matches("*/")
            .lines()
            .map(|line| line.trim().trim_start_matches(['#', '*']).trim())
            .collect::<Vec<_>>()
            .join(" ")
            .trim()
            .to_owned()
    })
}

fn line_at(text: &str, offset: usize) -> usize {
    text.get(..offset)
        .map_or(0, |before| before.matches('\n').count())
        + 1
}

#[cfg(test)]
mod tests;
