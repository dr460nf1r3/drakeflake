use drakeflake_render::{PackageAttr, split_option_name};
use drakeflake_validate::attr_name;
use rnix::ast;
use rowan::ast::AstNode as _;

use crate::error::EditError;
use crate::lines::apply;
use crate::list::{addition, gone, takes_bare_names};
use crate::listing::{Listing, path_of, scope_of_pkgs};
use crate::scope::{PKGS, in_scope};
use crate::sites::{Reach, called, dotted, entries, parsed};

const PACKAGES: &str = "packages";
const MAKERS: [&str; 2] = ["mkShell", "mkShellNoCC"];

/// The packages that the file lists by name for the development shell `shell`.
pub fn shell_packages(text: &str, shell: &str) -> Result<Vec<PackageAttr>, EditError> {
    let list = list_of(&parsed(text)?, shell)?;

    Ok(list
        .items()
        .filter_map(|item| package_path(&item))
        .map(|path| dotted(&path).into())
        .collect())
}

pub fn add_to_shell(text: &str, shell: &str, package: &PackageAttr) -> Result<String, EditError> {
    let list = list_of(&parsed(text)?, shell)?;
    let path = split_option_name(package.as_str());

    if list
        .items()
        .any(|item| package_path(&item).as_ref() == Some(&path))
    {
        return Err(EditError::PackageListed);
    }

    if !in_scope(list.syntax(), PKGS) {
        return Err(EditError::NotInScope(PKGS));
    }

    let listing = Listing {
        list,
        reach: Reach::Always,
    };

    let written = if takes_bare_names(&listing, &path) {
        dotted(&path)
    } else {
        format!("{PKGS}.{}", dotted(&path))
    };

    apply(text, vec![addition(text, &listing, &path, &written)?])
}

pub fn remove_from_shell(
    text: &str,
    shell: &str,
    package: &PackageAttr,
) -> Result<String, EditError> {
    let path = split_option_name(package.as_str());

    let listed: Vec<ast::Expr> = list_of(&parsed(text)?, shell)?
        .items()
        .filter(|item| package_path(item).as_ref() == Some(&path))
        .collect();

    match listed.as_slice() {
        [item] => apply(text, vec![(gone(text, item.syntax()), String::new())]),
        [] => Err(EditError::OtherForm),
        [..] => Err(EditError::PackageTwice),
    }
}

/// `packages` of the one `mkShell` call that a binding named `shell` holds.
fn list_of(root: &ast::Root, shell: &str) -> Result<ast::List, EditError> {
    let mut calls = root
        .syntax()
        .descendants()
        .filter_map(ast::AttrpathValue::cast)
        .filter(|binding| {
            binding
                .attrpath()
                .and_then(|path| path.attrs().last())
                .and_then(|name| attr_name(&name))
                .is_some_and(|name| name == shell)
        })
        .filter_map(|binding| arguments_of(&binding.value()?));

    let arguments = calls.next().ok_or(EditError::NoShell)?;

    if calls.next().is_some() {
        return Err(EditError::SeveralShells);
    }

    entries(&arguments)
        .into_iter()
        .find(|(path, _)| path.as_slice() == [PACKAGES])
        .and_then(|(_, binding)| plain_list(binding.value()?))
        .ok_or(EditError::NoShellList)
}

fn arguments_of(value: &ast::Expr) -> Option<ast::AttrSet> {
    let ast::Expr::Apply(call) = value else {
        return None;
    };

    let ast::Expr::AttrSet(arguments) = call.argument()? else {
        return None;
    };

    MAKERS
        .contains(&called(call)?.as_str())
        .then_some(arguments)
}

fn plain_list(value: ast::Expr) -> Option<ast::List> {
    let ast::Expr::With(with) = value else {
        return ast::List::cast(value.syntax().clone());
    };

    plain_list(with.body()?)
}

/// `None` for anything but `pkgs.a.b`, and `a.b` below `with pkgs;`.
fn package_path(item: &ast::Expr) -> Option<Vec<String>> {
    let mut path = path_of(item)?;

    if path.len() > 1 && path.first().is_some_and(|first| first == PKGS) {
        path.remove(0);
        return Some(path);
    }

    // A name that the file binds is not looked up in `pkgs`.
    let is_free = !in_scope(item.syntax(), path.first()?);
    (is_free && scope_of_pkgs(item.syntax()).is_some()).then_some(path)
}

#[cfg(test)]
mod tests;
