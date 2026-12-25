//! Inputs nothing mentions, and inputs that bring their own copy of one the flake has.

use std::collections::BTreeSet;

use drakeflake_flake::lock::LockedInput;
use drakeflake_validate::{Site, attr_name, site_at};
use rnix::{SyntaxKind, SyntaxNode, ast};
use rowan::ast::AstNode as _;

use crate::FLAKE_FILE;
use crate::edit::{can_follow, input_offset};
use crate::finding::{Finding, Fix, Kind};

/// flake-parts passes the inputs of one platform as `inputs'`.
const INPUT_SETS: [&str; 2] = ["inputs", "inputs'"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFile {
    /// Relative to the flake folder.
    pub name: String,
    pub text: String,
}

/// An input that only a function sees which takes all of `inputs` counts as unused. One that a
/// second copy could follow does not, since that is a use for it.
#[must_use = "only reads the files"]
pub fn input_findings(files: &[SourceFile], locked: &[LockedInput]) -> Vec<Finding> {
    let Some(flake) = files.iter().find(|file| file.name == FLAKE_FILE) else {
        return Vec::new();
    };

    let mentioned: BTreeSet<String> = files.iter().flat_map(|file| mentions(&file.text)).collect();

    let targets: BTreeSet<&str> = locked
        .iter()
        .flat_map(|parent| &parent.nested)
        .filter_map(|child| child.could_follow.as_deref())
        .collect();

    let site =
        |input: &str| input_offset(&flake.text, input).map(|offset| site_at(&flake.text, offset));

    let unused = locked
        .iter()
        .filter(|input| !mentioned.contains(&input.name) && !targets.contains(input.name.as_str()))
        .filter_map(|input| {
            Some(finding(
                Kind::UnusedInput,
                site(&input.name)?,
                input.name.clone(),
                Some(Fix::RemoveInput(input.name.clone())),
            ))
        });

    let copies = locked.iter().flat_map(|parent| {
        parent.nested.iter().filter_map(|child| {
            let target = child.could_follow.clone()?;

            let fix = can_follow(&flake.text, &parent.name, &child.name).then(|| Fix::Follow {
                parent: parent.name.clone(),
                child: child.name.clone(),
                target: target.clone(),
            });

            Some(finding(
                Kind::SecondCopy,
                site(&parent.name)?,
                format!("{}/{}", parent.name, child.name),
                fix,
            ))
        })
    });

    unused.chain(copies).collect()
}

/// The files that mention the input, apart from where `flake.nix` declares it.
#[must_use = "only reads the files"]
pub fn users_of<'a>(files: &'a [SourceFile], input: &str) -> Vec<&'a str> {
    files
        .iter()
        .filter(|file| mentions(&file.text).iter().any(|name| name == input))
        .map(|file| file.name.as_str())
        .collect()
}

fn finding(kind: Kind, site: Site, text: String, fix: Option<Fix>) -> Finding {
    Finding {
        kind,
        file: FLAKE_FILE.to_owned(),
        site,
        text,
        fix,
    }
}

/// Every name that could be an input in use. Options of the same name do not count.
fn mentions(text: &str) -> Vec<String> {
    let root = rnix::Root::parse(text).tree();
    let mut found = Vec::new();

    for node in root.syntax().descendants() {
        if let Some(select) = ast::Select::cast(node.clone()) {
            after_inputs(select.expr(), select.attrpath().as_ref(), &mut found);
        }

        if let Some(has) = ast::HasAttr::cast(node.clone()) {
            after_inputs(has.expr(), has.attrpath().as_ref(), &mut found);
        }

        if node.kind() == SyntaxKind::NODE_IDENT && is_use(&node) {
            found.push(node.text().to_string());
        }

        // `follows = "nixpkgs/lib"` and `getAttr "nixpkgs"`.
        if let Some(string) = ast::Str::cast(node)
            && let Some(content) = attr_name(&ast::Attr::Str(string))
            && let Some(first) = content.split('/').next()
        {
            found.push(first.to_owned());
        }
    }

    found
}

/// The name after `inputs` in `inputs.name` or `self.inputs.name`.
fn after_inputs(base: Option<ast::Expr>, path: Option<&ast::Attrpath>, found: &mut Vec<String>) {
    let mut last = base
        .filter(|base| matches!(base, ast::Expr::Ident(_)))
        .map(|base| base.syntax().text().to_string());

    for attr in path.into_iter().flat_map(ast::Attrpath::attrs) {
        let name = attr_name(&attr);

        if last.is_some_and(|last| INPUT_SETS.contains(&last.as_str()))
            && let Some(name) = &name
        {
            found.push(name.clone());
        }

        last = name;
    }
}

/// Neither the name of an attribute nor of a function argument.
fn is_use(ident: &SyntaxNode) -> bool {
    ident.parent().is_none_or(|parent| {
        !matches!(
            parent.kind(),
            SyntaxKind::NODE_ATTRPATH
                | SyntaxKind::NODE_PAT_ENTRY
                | SyntaxKind::NODE_PAT_BIND
                | SyntaxKind::NODE_IDENT_PARAM
        )
    })
}

#[cfg(test)]
mod tests;
