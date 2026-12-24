//! Packages that the configuration lists twice.

use core::ops::Range;

use drakeflake_validate::{attr_name, site_at};
use rnix::ast;
use rowan::ast::AstNode as _;

use crate::finding::{Finding, Fix, Kind, Replacement};
use crate::inputs::SourceFile;

const SYSTEM: &str = "environment.systemPackages";

struct Entry<'a> {
    file: &'a SourceFile,
    option: String,
    package: String,
    range: Range<usize>,
    /// Where the list starts that holds the entry.
    list: usize,
    /// Under no condition and in no function call that may leave it out.
    always: bool,
}

/// `used` are the files that set the system packages of the loaded host.
pub fn package_findings(
    files: &[SourceFile],
    used: &[String],
    generated: impl Fn(&SourceFile) -> bool,
) -> Vec<Finding> {
    // Generated files first, so the finding names the entry written by hand.
    let mut sorted: Vec<&SourceFile> = files.iter().collect();
    sorted.sort_by_key(|file| !generated(file));

    let mut seen: Vec<Entry<'_>> = Vec::new();
    let mut findings = Vec::new();

    for file in sorted {
        for entry in entries(file) {
            match seen.iter().find(|other| repeats(other, &entry, used)) {
                Some(first) if !generated(file) => findings.push(finding(first, &entry)),
                Some(_) => {}
                None => seen.push(entry),
            }
        }
    }

    findings
}

fn repeats(first: &Entry<'_>, next: &Entry<'_>, used: &[String]) -> bool {
    if first.package != next.package || first.option != next.option {
        return false;
    }

    let always = first.always && next.always;

    if first.file.name == next.file.name {
        return always || first.list == next.list;
    }

    let is_used = |file: &SourceFile| {
        let end = format!("/{}", file.name);
        used.iter().any(|path| path.ends_with(&end))
    };

    always && next.option == SYSTEM && is_used(first.file) && is_used(next.file)
}

fn finding(first: &Entry<'_>, next: &Entry<'_>) -> Finding {
    let place = site_at(&first.file.text, first.range.start);

    Finding {
        kind: Kind::RepeatedPackage {
            file: first.file.name.clone(),
            line: place.line,
        },
        file: next.file.name.clone(),
        site: site_at(&next.file.text, next.range.start),
        text: next.package.clone(),
        // Another host may import only one of two files.
        fix: (first.file.name == next.file.name)
            .then(|| removal(&next.file.text, next.range.clone()))
            .flatten()
            .map(Fix::Replace),
    }
}

/// The entry with the space before it.
fn removal(text: &str, range: Range<usize>) -> Option<Replacement> {
    let start = text.get(..range.start)?.trim_end().len();
    let range = start..range.end;

    Some(Replacement {
        old: text.get(range.clone())?.to_owned(),
        range,
        new: String::new(),
    })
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

            found.into_iter().map(move |(package, range, list)| Entry {
                file,
                option: option.clone(),
                package,
                range,
                list,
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
fn packages(expr: &ast::Expr, with_pkgs: bool, found: &mut Vec<(String, Range<usize>, usize)>) {
    if let ast::Expr::List(list) = expr {
        let start = usize::from(list.syntax().text_range().start());

        found.extend(list.items().filter_map(|item| {
            let range = item.syntax().text_range().into();
            Some((package(&item, with_pkgs)?, range, start))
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

        return ([with.body(), None], with_pkgs || of_pkgs);
    }

    if let ast::Expr::BinOp(op) = expr
        && op.operator() == Some(ast::BinOpKind::Concat)
    {
        return ([op.lhs(), op.rhs()], with_pkgs);
    }

    ([None, None], with_pkgs)
}

/// `pkgs.git` and, below `with pkgs;`, `git` are the same package.
fn package(item: &ast::Expr, with_pkgs: bool) -> Option<String> {
    let text = item.syntax().text().to_string();

    let plain = text
        .chars()
        .all(|ch| ch.is_alphanumeric() || matches!(ch, '.' | '-' | '_' | '\''));

    match text.strip_prefix("pkgs.") {
        Some(name) if plain => Some(name.to_owned()),
        None if plain && with_pkgs => Some(text),
        Some(_) | None => None,
    }
}

#[cfg(test)]
mod tests;
