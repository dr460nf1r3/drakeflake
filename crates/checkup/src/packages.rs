//! Packages that the configuration lists twice.

use core::ops::Range;
use std::collections::BTreeSet;

use drakeflake_validate::{attr_name, site_at};
use rnix::{SyntaxKind, SyntaxNode, ast};
use rowan::ast::AstNode as _;

use crate::finding::{Finding, Fix, Kind, Replacement};
use crate::inputs::SourceFile;
use crate::scope::{argument_of, is_bound};

struct Entry<'a> {
    file: &'a SourceFile,
    option: String,
    package: String,
    place: Place,
    /// Under no condition and in no function call that may leave it out.
    always: bool,
}

struct Place {
    /// Where the function starts that `pkgs` is an argument of.
    module: usize,
    /// Where the list starts that holds the entry.
    list: usize,
    start: usize,
    /// What a fix removes.
    gone: Range<usize>,
}

/// `used` are the files that set `option`, the packages of the loaded target.
pub fn package_findings(
    files: &[SourceFile],
    option: &str,
    used: &[String],
    generated: impl Fn(&SourceFile) -> bool,
) -> Vec<Finding> {
    // Generated files first, so the finding names the entry written by hand.
    let mut sorted: Vec<&SourceFile> = files.iter().collect();
    sorted.sort_by_key(|file| !generated(file));

    let used = used_names(files, used);
    let mut seen: Vec<Entry<'_>> = Vec::new();
    let mut findings = Vec::new();

    for file in sorted {
        for entry in entries(file) {
            match seen
                .iter()
                .find(|other| repeats(other, &entry, (option, &used)))
            {
                Some(first) if !generated(file) => findings.push(finding(first, &entry)),
                Some(_) => {}
                None => seen.push(entry),
            }
        }
    }

    findings
}

/// The path of `hosts/beta/a.nix` also ends with the name `a.nix`, so the longest name counts.
fn used_names<'a>(files: &'a [SourceFile], used: &[String]) -> BTreeSet<&'a str> {
    used.iter()
        .filter_map(|path| {
            files
                .iter()
                .map(|file| file.name.as_str())
                .filter(|name| {
                    path.strip_suffix(name)
                        .is_some_and(|folder| folder.ends_with('/'))
                })
                .max_by_key(|name| name.len())
        })
        .collect()
}

fn repeats(first: &Entry<'_>, next: &Entry<'_>, (option, used): (&str, &BTreeSet<&str>)) -> bool {
    if first.package != next.package || first.option != next.option {
        return false;
    }

    let always = first.always && next.always;

    if first.file.name == next.file.name {
        return first.place.module == next.place.module
            && (always || first.place.list == next.place.list);
    }

    always
        && next.option == option
        && [first, next]
            .iter()
            .all(|entry| used.contains(entry.file.name.as_str()))
}

fn finding(first: &Entry<'_>, next: &Entry<'_>) -> Finding {
    let place = site_at(&first.file.text, first.place.start);

    Finding {
        kind: Kind::RepeatedPackage {
            file: first.file.name.clone(),
            line: place.line,
        },
        file: next.file.name.clone(),
        site: site_at(&next.file.text, next.place.start),
        text: next.package.clone(),
        // Another host may import only one of two files.
        fix: (first.file.name == next.file.name)
            .then(|| removal(&next.file.text, next.place.gone.clone()))
            .flatten()
            .map(Fix::Replace),
    }
}

fn removal(text: &str, range: Range<usize>) -> Option<Replacement> {
    Some(Replacement {
        old: text.get(range.clone())?.to_owned(),
        range,
        new: String::new(),
    })
}

/// The whole line when the entry is alone on it. A line break before the entry stays otherwise,
/// since it can end a comment.
fn gone(item: &SyntaxNode) -> Range<usize> {
    let own: Range<usize> = item.text_range().into();

    let space = |side: Option<rnix::SyntaxElement>| {
        side.and_then(rnix::SyntaxElement::into_token)
            .filter(|token| token.kind() == SyntaxKind::TOKEN_WHITESPACE)
    };

    let before = space(item.prev_sibling_or_token());
    let after = space(item.next_sibling_or_token());

    let line_start = before
        .as_ref()
        .and_then(|token| Some(token.text().rfind('\n')? + 1));

    let line_end = after
        .as_ref()
        .and_then(|token| Some(token.text().find('\n')? + 1));

    let start = before.map_or(own.start, |token| token.text_range().start().into());

    match (line_start, line_end) {
        (Some(from), Some(to)) => start + from..own.end + to,
        (Some(_), None) => own.start..own.end + after.map_or(0, |token| token.text().len()),
        (None, _) => start..own.end,
    }
}

fn entries(file: &SourceFile) -> Vec<Entry<'_>> {
    rnix::Root::parse(&file.text)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::AttrpathValue::cast)
        .filter_map(|binding| {
            let (option, always) = placed(&binding)?;
            Some((option, always, binding.value()?))
        })
        .flat_map(|(option, always, value)| {
            let mut found = Vec::new();
            packages(&value, false, &mut found);

            found.into_iter().map(move |(package, place)| Entry {
                file,
                option: option.clone(),
                package,
                place,
                always,
            })
        })
        .collect()
}

/// The option of the binding when it holds packages, and whether it always counts.
fn placed(binding: &ast::AttrpathValue) -> Option<(String, bool)> {
    let mut path = names(binding)?;
    let mut always = true;

    for node in binding.syntax().ancestors().skip(1) {
        if let Some(outer) = ast::AttrpathValue::cast(node.clone()) {
            let mut whole = names(&outer)?;
            whole.append(&mut path);
            path = whole;
        }

        always &= !ast::Apply::can_cast(node.kind()) && !ast::IfElse::can_cast(node.kind());
    }

    if path.first().is_some_and(|name| name == "config") {
        path.remove(0);
    }

    let parts: Vec<&str> = path.iter().map(String::as_str).collect();

    matches!(
        parts.as_slice(),
        ["environment", "systemPackages"]
            | ["home", "packages"]
            | ["users", "users", _, "packages"]
    )
    .then(|| (path.join("."), always))
}

fn names(binding: &ast::AttrpathValue) -> Option<Vec<String>> {
    binding
        .attrpath()?
        .attrs()
        .map(|attr| attr_name(&attr))
        .collect()
}

/// The entries of the lists that `expr` always holds. `with_pkgs` is true below `with pkgs;`.
fn packages(expr: &ast::Expr, with_pkgs: bool, found: &mut Vec<(String, Place)>) {
    if let ast::Expr::List(list) = expr {
        found.extend(list.items().filter_map(|item| {
            let place = Place {
                module: argument_of(item.syntax(), "pkgs")?,
                list: list.syntax().text_range().start().into(),
                start: item.syntax().text_range().start().into(),
                gone: gone(item.syntax()),
            };

            Some((package(&item, with_pkgs)?, place))
        }));

        return;
    }

    let (inner, with_pkgs) = parts(expr, with_pkgs);

    for part in inner.into_iter().flatten() {
        packages(&part, with_pkgs, found);
    }
}

fn parts(expr: &ast::Expr, with_pkgs: bool) -> ([Option<ast::Expr>; 2], bool) {
    if let ast::Expr::Paren(paren) = expr {
        return ([paren.expr(), None], with_pkgs);
    }

    if let ast::Expr::With(with) = expr {
        let of_pkgs = with
            .namespace()
            .is_some_and(|scope| scope.syntax().text() == "pkgs");

        // The innermost scope wins, so below another one a bare name may be another package.
        return ([with.body(), None], of_pkgs);
    }

    if let ast::Expr::BinOp(op) = expr
        && op.operator() == Some(ast::BinOpKind::Concat)
    {
        return ([op.lhs(), op.rhs()], with_pkgs);
    }

    ([None, None], with_pkgs)
}

/// `pkgs.git` and, below `with pkgs;`, `git` are the same package, unless the file itself binds `git`.
fn package(item: &ast::Expr, with_pkgs: bool) -> Option<String> {
    let text = item.syntax().text().to_string();

    let plain = text
        .chars()
        .all(|ch| ch.is_alphanumeric() || matches!(ch, '.' | '-' | '_' | '\''));

    match text.strip_prefix("pkgs.") {
        Some(name) if plain => Some(name.to_owned()),
        None if plain && with_pkgs => {
            let name = text.split('.').next()?;
            (!is_bound(item.syntax(), name)).then_some(text)
        }
        Some(_) | None => None,
    }
}

#[cfg(test)]
mod tests;
