use core::ops::Range;

use drakeflake_render::{OptionName, PackageAttr, split_option_name};
use drakeflake_validate::attr_name;
use rnix::{SyntaxNode, ast};
use rowan::ast::AstNode as _;

use crate::lines::range_of;
use crate::scope::{PKGS, binder, binders};
use crate::settings::option_names;
use crate::sites::{Kind, Reach, called, dotted, sites};

/// A package in a list of the system or of a user, without those whose name the file gives another meaning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedPackage {
    option: OptionName,
    package: PackageAttr,
    range: Range<usize>,
    /// Where the function starts that `pkgs` is an argument of.
    module: usize,
    list: usize,
    reach: Reach,
    /// Nix drops a list when another one has a higher priority.
    priority: Vec<String>,
}

impl ListedPackage {
    #[must_use = "only reads the entry"]
    pub const fn option(&self) -> &OptionName {
        &self.option
    }

    #[must_use = "only reads the entry"]
    pub const fn package(&self) -> &PackageAttr {
        &self.package
    }

    #[must_use = "only reads the entry"]
    pub fn range(&self) -> Range<usize> {
        self.range.clone()
    }

    /// Whether one of two entries of the same file can go.
    #[must_use = "only compares"]
    pub fn repeats(&self, other: &Self) -> bool {
        self.is_same(other)
            && self.module == other.module
            && (self.list == other.list || self.counts_with(other))
    }

    /// Whether one of two entries can go when a configuration imports both files.
    #[must_use = "only compares"]
    pub fn repeats_across_files(&self, other: &Self) -> bool {
        self.is_same(other) && self.counts_with(other)
    }

    fn is_same(&self, other: &Self) -> bool {
        self.option == other.option && self.package == other.package
    }

    fn counts_with(&self, other: &Self) -> bool {
        self.reach == Reach::Always
            && other.reach == Reach::Always
            && self.priority == other.priority
    }
}

pub struct Listing {
    pub list: ast::List,
    pub reach: Reach,
}

pub struct Entry {
    pub node: SyntaxNode,
    /// Where the file reads `pkgs` for it.
    pub scope: SyntaxNode,
    /// Below `pkgs`.
    pub path: Vec<String>,
    /// The name in the file that does not mean what it says.
    pub hidden: Option<String>,
}

/// In the order of the file. One with a syntax error is read as far as possible.
#[must_use = "only reads the text"]
pub fn listed_packages(text: &str) -> Vec<ListedPackage> {
    let root = rnix::Root::parse(text).tree();
    let mut found = Vec::new();

    for option in option_names(&root) {
        if !holds_packages(&option) {
            continue;
        }

        for listing in listings(&root, &option) {
            let priority = priority(&listing.list);

            found.extend(entries(&listing).filter_map(|entry| {
                let module = binder(&entry.scope, PKGS).filter(|_| entry.hidden.is_none())?;

                Some(ListedPackage {
                    option: option.clone(),
                    package: dotted(&entry.path).into(),
                    range: range_of(&entry.node),
                    module: range_of(&module).start,
                    list: range_of(listing.list.syntax()).start,
                    reach: listing.reach,
                    priority: priority.clone(),
                })
            }));
        }
    }

    found.sort_by_key(|listed| listed.range.start);
    found
}

fn holds_packages(option: &OptionName) -> bool {
    let path = split_option_name(option.as_str());
    let path: Vec<&str> = path.iter().map(String::as_str).collect();

    matches!(
        path.as_slice(),
        ["environment", "systemPackages"]
            | ["home", "packages"]
            | ["users", "users", _, "packages"]
            | ["home-manager", "users", _, "home", "packages"]
    )
}

fn priority(list: &ast::List) -> Vec<String> {
    list.syntax()
        .ancestors()
        .filter_map(ast::Apply::cast)
        .filter_map(|apply| match called(&apply)?.as_str() {
            name @ ("mkDefault" | "mkForce") => Some(name.to_owned()),
            "mkOverride" => Some(apply.lambda()?.syntax().text().to_string()),
            _ => None,
        })
        .collect()
}

pub fn listings(root: &ast::Root, option: &OptionName) -> Vec<Listing> {
    let mut found = Vec::new();

    for site in sites(root, option) {
        if site.kind == Kind::Whole
            && let Some(value) = site.steps.last().and_then(|step| step.binding.value())
        {
            collect(&value, site.reach, &mut found);
        }
    }

    found
}

fn collect(expr: &ast::Expr, reach: Reach, found: &mut Vec<Listing>) {
    if let ast::Expr::List(list) = expr {
        found.push(Listing {
            list: list.clone(),
            reach,
        });

        return;
    }

    let (inner, inner_reach) = parts(expr);

    for part in inner.into_iter().flatten() {
        collect(&part, reach.max(inner_reach), found);
    }
}

fn parts(expr: &ast::Expr) -> (Vec<Option<ast::Expr>>, Reach) {
    if let ast::Expr::Paren(paren) = expr {
        (vec![paren.expr()], Reach::Always)
    } else if let ast::Expr::With(with) = expr {
        (vec![with.body()], Reach::Always)
    } else if let ast::Expr::LetIn(let_in) = expr {
        (vec![let_in.body()], Reach::Always)
    } else if let ast::Expr::IfElse(if_else) = expr {
        (
            vec![if_else.body(), if_else.else_body()],
            Reach::Conditional,
        )
    } else if let ast::Expr::BinOp(op) = expr
        && op.operator() == Some(ast::BinOpKind::Concat)
    {
        (vec![op.lhs(), op.rhs()], Reach::Always)
    } else if let ast::Expr::Apply(apply) = expr {
        applied(apply)
    } else {
        (Vec::new(), Reach::Always)
    }
}

fn applied(apply: &ast::Apply) -> (Vec<Option<ast::Expr>>, Reach) {
    match called(apply).as_deref() {
        Some("mkBefore" | "mkAfter" | "mkOrder" | "mkDefault" | "mkForce" | "mkOverride") => {
            (vec![apply.argument()], Reach::Always)
        }
        Some("mkIf" | "optionals") => (vec![apply.argument()], Reach::Conditional),
        Some("mkMerge") => {
            let Some(ast::Expr::List(values)) = apply.argument() else {
                return (Vec::new(), Reach::Always);
            };

            (values.items().map(Some).collect(), Reach::Always)
        }
        Some(_) | None => (Vec::new(), Reach::Always),
    }
}

pub fn entries(listing: &Listing) -> impl Iterator<Item = Entry> + use<> {
    listing.list.items().filter_map(|item| entry(&item))
}

/// `None` for anything but `pkgs.a.b`, and `a.b` below `with pkgs;`.
fn entry(item: &ast::Expr) -> Option<Entry> {
    let node = item.syntax().clone();
    let mut path = path_of(item)?;
    let first = path.first()?.clone();

    if first == PKGS && path.len() > 1 {
        path.remove(0);
        let hidden = (!is_argument(&node)).then_some(first);

        return Some(Entry {
            scope: node.clone(),
            node,
            path,
            hidden,
        });
    }

    let scope = scope_of_pkgs(&node)?;

    let hidden = if binders(&node, &first).next().is_some() {
        Some(first)
    } else {
        (!is_argument(&scope)).then(|| PKGS.to_owned())
    };

    Some(Entry {
        node,
        scope,
        path,
        hidden,
    })
}

pub fn path_of(item: &ast::Expr) -> Option<Vec<String>> {
    if let ast::Expr::Ident(ident) = item {
        return Some(vec![ident.syntax().text().to_string()]);
    }

    let ast::Expr::Select(select) = item else {
        return None;
    };

    let ast::Expr::Ident(base) = select.expr()? else {
        return None;
    };

    if select.default_expr().is_some() {
        return None;
    }

    let mut path = vec![base.syntax().text().to_string()];

    for attr in select.attrpath()?.attrs() {
        path.push(attr_name(&attr)?);
    }

    Some(path)
}

/// Bound by modules only. A module of Home Manager can be inside of one of the system.
pub fn is_argument(node: &SyntaxNode) -> bool {
    let mut scopes = binders(node, PKGS).peekable();

    let is_module = |scope: SyntaxNode| {
        ast::Lambda::cast(scope)
            .and_then(|lambda| lambda.param())
            .is_some_and(|param| matches!(param, ast::Param::Pattern(_)))
    };

    scopes.peek().is_some() && scopes.all(is_module)
}

/// The innermost `with` around `node` when it is `with pkgs;`.
pub fn scope_of_pkgs(node: &SyntaxNode) -> Option<SyntaxNode> {
    let with = node.ancestors().find_map(ast::With::cast)?;
    (with.namespace()?.syntax().text() == PKGS).then(|| with.syntax().clone())
}

#[cfg(test)]
mod tests;
