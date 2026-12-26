use core::ops::Range;

use drakeflake_render::{OptionName, PackageAttr, split_option_name};
use rnix::{SyntaxElement, SyntaxKind, SyntaxNode, ast};
use rowan::ast::AstNode as _;

use crate::error::EditError;
use crate::insert::insert;
use crate::lines::{Edit, apply, indentation, line_indentation, range_of, whole_line};
use crate::listing::{Listing, entries, is_argument, listings, path_of, scope_of_pkgs};
use crate::scope::{PKGS, binders, has_comments, provide};
use crate::sites::{Reach, dotted, parsed, sites};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removed {
    pub text: String,
    /// The entry counted only under a condition.
    pub conditional: bool,
}

/// Adds to the first plain list of the option, or sets the option when the file does not.
pub fn add_package(
    text: &str,
    option: &OptionName,
    package: &PackageAttr,
) -> Result<String, EditError> {
    let root = parsed(text)?;
    let path = split_option_name(package.as_str());
    let full = format!("{PKGS}.{}", dotted(&path));

    if sites(&root, option).is_empty() {
        let done = insert(text, option, &format!("[ {full} ]"))?;

        let hidden = listings(&parsed(&done)?, option)
            .iter()
            .flat_map(entries)
            .find_map(|entry| entry.hidden);

        return hidden.map_or(Ok(done), |name| Err(EditError::Hidden(name)));
    }

    let mut plain = listings(&root, option);
    plain.retain(|listing| listing.reach == Reach::Always);

    if plain
        .iter()
        .flat_map(entries)
        .any(|entry| entry.hidden.is_none() && entry.path == path)
    {
        return Err(EditError::PackageListed);
    }

    let listing = plain.first().ok_or(EditError::NoList)?;
    let node = listing.list.syntax();

    if binders(node, PKGS).next().is_some() && !is_argument(node) {
        return Err(EditError::Hidden(PKGS.to_owned()));
    }

    let written = if takes_bare_names(listing, &path) {
        dotted(&path)
    } else {
        full
    };

    let mut edits = provide(text, node, PKGS)?;
    edits.push(addition(text, listing, &path, &written)?);
    apply(text, edits)
}

pub fn remove_package(
    text: &str,
    option: &OptionName,
    package: &PackageAttr,
) -> Result<Removed, EditError> {
    let root = parsed(text)?;
    let path = split_option_name(package.as_str());

    let (clear, hidden): (Vec<_>, Vec<_>) = listings(&root, option)
        .iter()
        .filter(|listing| listing.reach != Reach::Computed)
        .flat_map(|listing| entries(listing).map(|entry| (entry, listing.reach)))
        .filter(|(entry, _)| entry.path == path)
        .partition(|(entry, _)| entry.hidden.is_none());

    match clear.as_slice() {
        [(entry, reach)] => Ok(Removed {
            text: apply(text, vec![(gone(text, &entry.node), String::new())])?,
            conditional: *reach == Reach::Conditional,
        }),
        [] => Err(hidden
            .into_iter()
            .find_map(|(entry, _)| entry.hidden)
            .map_or(EditError::OtherForm, EditError::Hidden)),
        [..] => Err(EditError::PackageTwice),
    }
}

pub fn takes_bare_names(listing: &Listing, path: &[String]) -> bool {
    let node = listing.list.syntax();

    let free = path.first().is_some_and(|first| {
        drakeflake_render::is_identifier(first) && binders(node, first).next().is_none()
    });

    let mut names = listing.list.items().filter_map(|item| path_of(&item));

    let all_full = listing.list.items().next().is_some()
        && names.all(|name| name.first().is_some_and(|first| first == PKGS));

    free && !all_full && scope_of_pkgs(node).is_some()
}

pub fn addition(
    text: &str,
    listing: &Listing,
    path: &[String],
    written: &str,
) -> Result<Edit, EditError> {
    let nodes: Vec<SyntaxNode> = listing
        .list
        .items()
        .map(|item| item.syntax().clone())
        .collect();

    let Some(first) = nodes.first() else {
        return into_empty(text, &listing.list, written);
    };

    let names: Option<Vec<String>> = listing.list.items().map(|item| sort_key(&item)).collect();
    let key = dotted(path).to_lowercase();

    let before = names
        .filter(|names| names.len() > 1 && names.is_sorted())
        .map_or(nodes.len(), |names| {
            names.partition_point(|name| *name <= key)
        });

    let start = |node: &SyntaxNode| range_of(node).start;

    let spread = if nodes.len() == 1 {
        indentation(text, start(first)).is_some()
    } else {
        nodes.windows(2).all(|pair| match pair {
            [one, next] => text
                .get(range_of(one).end..start(next))
                .is_some_and(|between| between.contains('\n')),
            _ => true,
        })
    };

    let inner = nodes
        .iter()
        .find_map(|node| indentation(text, start(node)))
        .filter(|_| spread);

    let neighbour = before.checked_sub(1).and_then(|at| nodes.get(at));

    let (at, new) = match (neighbour, inner) {
        (Some(node), Some(inner)) => (
            line_end(node.next_sibling_or_token()).unwrap_or_else(|| range_of(node).end),
            format!("\n{inner}{written}"),
        ),
        (Some(node), None) => (range_of(node).end, format!(" {written}")),
        (None, Some(inner)) => (start(first), format!("{written}\n{inner}")),
        (None, None) => (start(first), format!("{written} ")),
    };

    Ok((at..at, new))
}

fn sort_key(item: &ast::Expr) -> Option<String> {
    let mut path = path_of(item)?;

    if path.len() > 1 && path.first().is_some_and(|first| first == PKGS) {
        path.remove(0);
    }

    Some(dotted(&path).to_lowercase())
}

/// Behind the comments that end the line, unless something else follows on it.
fn line_end(mut next: Option<SyntaxElement>) -> Option<usize> {
    while let Some(token) = next?.into_token() {
        if token.kind() == SyntaxKind::TOKEN_WHITESPACE && token.text().contains('\n') {
            return Some(token.text_range().start().into());
        }

        next = token.next_sibling_or_token();
    }

    None
}

fn into_empty(text: &str, list: &ast::List, written: &str) -> Result<Edit, EditError> {
    let open = list.l_brack_token().ok_or(EditError::NoList)?.text_range();
    let close = list.r_brack_token().ok_or(EditError::NoList)?.text_range();
    let (open, close) = (usize::from(open.end()), usize::from(close.start()));

    if !has_comments(list.syntax()) {
        return Ok((open..close, format!(" {written} ")));
    }

    if indentation(text, close).is_none() {
        return Ok((close..close, format!("{written} ")));
    }

    let outer = line_indentation(text, close);
    let at = text.get(..close).unwrap_or_default().trim_end().len();
    Ok((at..at, format!("\n{outer}  {written}")))
}

/// With the comment behind it, when nothing else is on the line.
pub fn gone(text: &str, node: &SyntaxNode) -> Range<usize> {
    let own = range_of(node);
    let line = whole_line(text, own.clone());

    if line != own {
        return line;
    }

    if indentation(text, own.start).is_some() {
        let behind = text.get(own.end..).unwrap_or_default();
        own.start..own.end + behind.len() - behind.trim_start_matches(' ').len()
    } else {
        let before = text.get(..own.start).unwrap_or_default();
        own.start - (before.len() - before.trim_end_matches(' ').len())..own.end
    }
}

#[cfg(test)]
mod tests;
