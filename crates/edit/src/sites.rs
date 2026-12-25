use drakeflake_render::{OptionName, split_option_name};
use drakeflake_validate::attr_name;
use rnix::ast::{self, HasEntry as _};
use rowan::ast::AstNode as _;

use crate::error::EditError;

pub const CONFIG: &str = "config";
const IMPORTS: &str = "imports";

/// From sure to unsure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reach {
    Always,
    Conditional,
    Computed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Whole,
    Part,
    Inherited,
}

/// A set on the way to a setting, and the binding in it that leads there.
#[derive(Debug, Clone)]
pub struct Step {
    pub set: ast::AttrSet,
    pub path: Vec<String>,
    pub binding: ast::AttrpathValue,
}

#[derive(Debug, Clone)]
pub struct Site {
    /// Starts behind the last function, `let`, `rec` or condition, since a value cannot be moved out of one.
    pub steps: Vec<Step>,
    pub reach: Reach,
    pub kind: Kind,
}

struct Place {
    path: Vec<String>,
    steps: Vec<Step>,
    reach: Reach,
}

impl Place {
    fn inside(&self, reach: Reach) -> Self {
        Self {
            path: self.path.clone(),
            steps: Vec::new(),
            reach: self.reach.max(reach),
        }
    }
}

struct Walk<'a> {
    wanted: &'a [String],
    sites: Vec<Site>,
}

impl Walk<'_> {
    fn opt(&mut self, expr: Option<ast::Expr>, at: &Place) {
        if let Some(expr) = expr {
            self.expr(&expr, at);
        }
    }

    fn expr(&mut self, expr: &ast::Expr, at: &Place) {
        match expr {
            ast::Expr::AttrSet(set) => self.set(set, at),
            ast::Expr::Paren(paren) => self.opt(paren.expr(), at),
            ast::Expr::Lambda(lambda) => self.opt(lambda.body(), &at.inside(Reach::Always)),
            ast::Expr::LetIn(let_in) => self.opt(let_in.body(), &at.inside(Reach::Always)),
            ast::Expr::With(with) => self.opt(with.body(), &at.inside(Reach::Always)),
            ast::Expr::Assert(assert) => self.opt(assert.body(), &at.inside(Reach::Always)),
            ast::Expr::IfElse(if_else) => {
                let branch = at.inside(Reach::Conditional);
                self.opt(if_else.body(), &branch);
                self.opt(if_else.else_body(), &branch);
            }
            ast::Expr::Apply(apply) => {
                let reach = match called(apply).as_deref() {
                    Some("mkMerge" | "mkDefault" | "mkForce" | "mkOverride") => Reach::Always,
                    Some("mkIf") => Reach::Conditional,
                    Some(_) | None => Reach::Computed,
                };

                self.opt(apply.argument(), &at.inside(reach));
            }
            ast::Expr::List(list) => {
                for item in list.items() {
                    self.expr(&item, &at.inside(Reach::Always));
                }
            }
            ast::Expr::BinOp(op) => {
                let side = at.inside(Reach::Computed);
                self.opt(op.lhs(), &side);
                self.opt(op.rhs(), &side);
            }
            ast::Expr::Error(_)
            | ast::Expr::Select(_)
            | ast::Expr::Str(_)
            | ast::Expr::PathAbs(_)
            | ast::Expr::PathRel(_)
            | ast::Expr::PathHome(_)
            | ast::Expr::PathSearch(_)
            | ast::Expr::Literal(_)
            | ast::Expr::LegacyLet(_)
            | ast::Expr::Root(_)
            | ast::Expr::UnaryOp(_)
            | ast::Expr::Ident(_)
            | ast::Expr::HasAttr(_)
            | ast::Expr::CurPos(_) => {}
        }
    }

    fn set(&mut self, set: &ast::AttrSet, at: &Place) {
        let steps = if set.rec_token().is_some() {
            Vec::new()
        } else {
            at.steps.clone()
        };

        for name in inherited(set) {
            let mut path = at.path.clone();
            path.push(name);

            if self.wanted.starts_with(&path) || path.starts_with(self.wanted) {
                self.record(steps.clone(), at.reach, Kind::Inherited);
            }
        }

        for (mut names, binding) in entries(set) {
            if at.path.is_empty() && names == [IMPORTS] {
                self.opt(binding.value(), &at.inside(Reach::Always));
                continue;
            }

            if at.path.is_empty() && names.first().is_some_and(|name| name == CONFIG) {
                names.remove(0);
            }

            let value = binding.value();
            let mut path = at.path.clone();
            path.append(&mut names);

            let mut steps = steps.clone();

            steps.push(Step {
                set: set.clone(),
                path: at.path.clone(),
                binding,
            });

            if path == self.wanted {
                self.record(steps, at.reach, Kind::Whole);
            } else if path.starts_with(self.wanted) {
                self.record(steps, at.reach, Kind::Part);
            } else if self.wanted.starts_with(&path) {
                let next = Place {
                    path,
                    steps,
                    reach: at.reach,
                };

                self.opt(value, &next);
            } else {
                // Another option.
            }
        }
    }

    fn record(&mut self, steps: Vec<Step>, reach: Reach, kind: Kind) {
        self.sites.push(Site { steps, reach, kind });
    }
}

pub fn sites(root: &ast::Root, option: &OptionName) -> Vec<Site> {
    let wanted = split_option_name(option.as_str());

    let mut walk = Walk {
        wanted: &wanted,
        sites: Vec::new(),
    };

    let top = Place {
        path: Vec::new(),
        steps: Vec::new(),
        reach: Reach::Always,
    };

    walk.opt(root.expr(), &top);
    walk.sites
}

pub fn parsed(text: &str) -> Result<ast::Root, EditError> {
    let parsed = rnix::Root::parse(text);

    if parsed.errors().is_empty() {
        Ok(parsed.tree())
    } else {
        Err(EditError::Syntax)
    }
}

/// The steps to the one binding that sets the whole option. The last one holds it.
pub fn only_site(root: &ast::Root, option: &OptionName) -> Result<(Site, Step), EditError> {
    let mut found = sites(root, option);
    let site = found.pop().ok_or(EditError::NotFound)?;

    if !found.is_empty() {
        return Err(EditError::Several);
    }

    match site.kind {
        _ if site.reach == Reach::Computed => Err(EditError::Computed),
        Kind::Part => Err(EditError::Partly),
        Kind::Inherited => Err(EditError::Inherited),
        Kind::Whole => {
            let step = site.steps.last().cloned().ok_or(EditError::NotFound)?;
            Ok((site, step))
        }
    }
}

/// The name of `option` in this file. A module of Home Manager leaves out the user.
///
/// A file that names Home Manager can hold a system option of the same name, so it needs the full one.
#[must_use = "only reads the text"]
pub fn name_in(text: &str, option: &OptionName) -> Option<OptionName> {
    let root = parsed(text).ok()?;

    if !sites(&root, option).is_empty() {
        return Some(option.clone());
    }

    let parts = split_option_name(option.as_str());

    let [area, users, _, rest @ ..] = parts.as_slice() else {
        return None;
    };

    if area != "home-manager" || users != "users" || names_home_manager(&root) {
        return None;
    }

    let inside = OptionName::from(dotted(rest));
    (!sites(&root, &inside).is_empty()).then_some(inside)
}

/// `programs.home-manager` is an option of Home Manager itself.
fn names_home_manager(root: &ast::Root) -> bool {
    let mut paths = root.syntax().descendants().filter_map(ast::Attrpath::cast);

    paths.any(|path| {
        let names: Vec<Option<String>> = path.attrs().map(|attr| attr_name(&attr)).collect();

        let Some(at) = names
            .iter()
            .position(|name| name.as_deref() == Some("home-manager"))
        else {
            return false;
        };

        let above = at.checked_sub(1).map_or_else(
            || {
                let outer = path.syntax().ancestors().skip(2);

                outer
                    .filter_map(ast::AttrpathValue::cast)
                    .find_map(|binding| names_of(&binding)?.pop())
            },
            |at| names.get(at).cloned().flatten(),
        );

        above.as_deref() != Some("programs")
    })
}

#[must_use = "only builds the name"]
pub fn dotted(parts: &[String]) -> String {
    let names: Vec<String> = parts
        .iter()
        .map(|part| drakeflake_render::render_attr_name(part))
        .collect();

    names.join(".")
}

/// The name of the function that an application calls in the end.
pub fn called(apply: &ast::Apply) -> Option<String> {
    let function = apply.lambda()?;

    if let ast::Expr::Apply(inner) = &function {
        return called(inner);
    }

    if let ast::Expr::Select(select) = &function {
        return attr_name(&select.attrpath()?.attrs().last()?);
    }

    Some(function.syntax().text().to_string())
}

pub fn inherited(set: &ast::AttrSet) -> impl Iterator<Item = String> {
    set.inherits()
        .flat_map(|inherit| inherit.attrs())
        .filter_map(|attr| attr_name(&attr))
}

/// Without the names that are computed.
#[must_use = "only reads the set"]
pub fn entries(set: &ast::AttrSet) -> Vec<(Vec<String>, ast::AttrpathValue)> {
    set.attrpath_values()
        .filter_map(|node| Some((names_of(&node)?, node)))
        .collect()
}

pub fn names_of(binding: &ast::AttrpathValue) -> Option<Vec<String>> {
    binding
        .attrpath()?
        .attrs()
        .map(|attr| attr_name(&attr))
        .collect()
}

#[must_use = "only reads the node"]
pub fn set_of(node: &ast::AttrpathValue) -> Option<ast::AttrSet> {
    let ast::Expr::AttrSet(set) = node.value()? else {
        return None;
    };

    Some(set)
}
