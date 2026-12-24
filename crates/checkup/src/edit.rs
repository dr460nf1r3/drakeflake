//! Changes to the inputs in `flake.nix` that keep everything else as it is written.

use core::ops::Range;

use drakeflake_render::render_attr_name;
use drakeflake_validate::attr_name;
use rnix::ast::{self, HasEntry as _};
use rowan::ast::AstNode as _;

const INPUTS: &str = "inputs";

/// `path` starts below `inputs`, however the file spells it.
struct Binding {
    path: Vec<String>,
    node: ast::AttrpathValue,
}

impl Binding {
    fn range(&self) -> Range<usize> {
        range_of(self.node.syntax())
    }

    /// The attribute path as written, up to the name of the input.
    fn written_input(&self) -> Option<String> {
        let attrs: Vec<String> = self
            .node
            .attrpath()?
            .attrs()
            .map(|attr| attr.syntax().text().to_string())
            .collect();

        let end = (attrs.len() + 1).checked_sub(self.path.len())?;
        Some(attrs.get(..end)?.join("."))
    }
}

pub fn input_offset(text: &str, input: &str) -> Option<usize> {
    bindings(text)
        .iter()
        .find(|binding| binding.path.first().is_some_and(|first| first == input))
        .map(|binding| binding.range().start)
}

pub fn can_follow(text: &str, parent: &str, child: &str) -> bool {
    follow(text, parent, child, parent).is_some()
}

/// `None` when the flake declares the input in a way that is not edited.
pub fn follow(text: &str, parent: &str, child: &str, target: &str) -> Option<String> {
    let all = bindings(text);
    let target = drakeflake_render::render_string(target);
    let follows = format!("{}.follows = {target};", render_attr_name(child));

    let mine: Vec<&Binding> = all
        .iter()
        .filter(|binding| binding.path.first().is_some_and(|first| first == parent))
        .collect();

    for binding in &mine {
        let rest = binding.path.get(1..)?;

        // `inputs.child` is declared already.
        if let [inputs, name, ..] = rest
            && inputs == INPUTS
            && name == child
        {
            return None;
        }

        let Some(set) = set_of(&binding.node) else {
            continue;
        };

        match rest {
            [] => {
                if declares_input(&set, child) {
                    return None;
                }

                let nested = entries(&set)
                    .iter()
                    .find(|(path, _)| path.as_slice() == [INPUTS])
                    .and_then(|(_, node)| set_of(node));

                return nested.map_or_else(
                    || insert_into(text, &set, &format!("{INPUTS}.{follows}")),
                    |nested| insert_into(text, &nested, &follows),
                );
            }
            [inputs] if inputs == INPUTS => {
                return if declares(&set, child) {
                    None
                } else {
                    insert_into(text, &set, &follows)
                };
            }
            _ => {}
        }
    }

    let last = mine.last()?;
    let statement = format!("{}.{INPUTS}.{follows}", last.written_input()?);
    Some(insert_after(
        text,
        last.range().end,
        last.range().start,
        &statement,
    ))
}

fn declares_input(set: &ast::AttrSet, child: &str) -> bool {
    entries(set)
        .iter()
        .any(|(path, node)| match path.as_slice() {
            [inputs, name, ..] => inputs == INPUTS && name == child,
            [inputs] if inputs == INPUTS => {
                set_of(node).is_some_and(|inner| declares(&inner, child))
            }
            _ => false,
        })
}

fn set_of(node: &ast::AttrpathValue) -> Option<ast::AttrSet> {
    let ast::Expr::AttrSet(set) = node.value()? else {
        return None;
    };

    Some(set)
}

fn declares(set: &ast::AttrSet, name: &str) -> bool {
    entries(set)
        .iter()
        .any(|(path, _)| path.first().is_some_and(|first| first == name))
}

/// `None` when the input is not declared here.
pub fn remove_input(text: &str, input: &str) -> Option<String> {
    let mut gone: Vec<Range<usize>> = bindings(text)
        .iter()
        .filter(|binding| binding.path.first().is_some_and(|first| first == input))
        .map(|binding| whole_line(text, binding.range()))
        .collect();

    if gone.is_empty() {
        return None;
    }

    gone.extend(argument(text, input));
    gone.sort_unstable_by_key(|range| core::cmp::Reverse(range.start));

    let mut text = text.to_owned();

    for range in gone {
        text.replace_range(range, "");
    }

    Some(text)
}

fn bindings(text: &str) -> Vec<Binding> {
    let Some(ast::Expr::AttrSet(flake)) = rnix::Root::parse(text).tree().expr() else {
        return Vec::new();
    };

    let mut found = Vec::new();

    for (path, node) in entries(&flake) {
        match path.as_slice() {
            [inputs] if inputs == INPUTS => {
                let inner = set_of(&node).map(|set| entries(&set)).unwrap_or_default();

                found.extend(inner.into_iter().map(|(rest, inner_node)| Binding {
                    path: rest,
                    node: inner_node,
                }));
            }
            [inputs, rest @ ..] if inputs == INPUTS => found.push(Binding {
                path: rest.to_vec(),
                node,
            }),
            _ => {}
        }
    }

    found
}

fn entries(set: &ast::AttrSet) -> Vec<(Vec<String>, ast::AttrpathValue)> {
    set.attrpath_values()
        .filter_map(|node| {
            let path = node
                .attrpath()?
                .attrs()
                .map(|attr| attr_name(&attr))
                .collect::<Option<Vec<_>>>()?;

            Some((path, node))
        })
        .collect()
}

/// The argument of `outputs` with one of its commas.
fn argument(text: &str, input: &str) -> Option<Range<usize>> {
    let ast::Expr::AttrSet(flake) = rnix::Root::parse(text).tree().expr()? else {
        return None;
    };

    let outputs = entries(&flake)
        .into_iter()
        .find(|(path, _)| path.as_slice() == ["outputs"])?;

    let ast::Expr::Lambda(lambda) = outputs.1.value()? else {
        return None;
    };

    let ast::Param::Pattern(pattern) = lambda.param()? else {
        return None;
    };

    let names: Vec<(String, Range<usize>)> = pattern
        .pat_entries()
        .filter_map(|entry| {
            let name = entry.ident()?.syntax().text().to_string();
            Some((name, range_of(entry.syntax())))
        })
        .collect();

    let at = names.iter().position(|(name, _)| name == input)?;
    let own = names.get(at)?.1.clone();

    let next = names.get(at + 1).map(|(_, range)| range.start).or_else(|| {
        let dots = pattern.ellipsis_token()?;
        Some(usize::from(dots.text_range().start()))
    });

    Some(
        match (next, at.checked_sub(1).and_then(|at| names.get(at))) {
            (Some(next), _) => own.start..next,
            (None, Some((_, previous))) => previous.end..own.end,
            (None, None) => own,
        },
    )
}

fn insert_into(text: &str, set: &ast::AttrSet, statement: &str) -> Option<String> {
    let last = range_of(set.entries().last()?.syntax());
    Some(insert_after(text, last.end, last.start, statement))
}

/// On a line of its own when the neighbour at `start..end` has one.
fn insert_after(text: &str, end: usize, start: usize, statement: &str) -> String {
    let addition = indentation(text, start).map_or_else(
        || format!(" {statement}"),
        |indentation| format!("\n{indentation}{statement}"),
    );

    let at = if addition.starts_with('\n') {
        end + comment_length(text, end)
    } else {
        end
    };

    let (before, after) = text.split_at_checked(at).unwrap_or((text, ""));
    format!("{before}{addition}{after}")
}

/// With its comment and line break when nothing else is on the line.
fn whole_line(text: &str, range: Range<usize>) -> Range<usize> {
    let Some(indentation) = indentation(text, range.start) else {
        return range;
    };

    let end = range.end + comment_length(text, range.end);
    let rest = text.get(end..).unwrap_or_default();

    if rest.starts_with('\n') {
        range.start - indentation.len()..end + 1
    } else {
        range
    }
}

/// `None` when something else stands before `at` on its line.
fn indentation(text: &str, at: usize) -> Option<&str> {
    let before = text.get(..at)?;
    let line = before.rsplit('\n').next()?;
    line.trim().is_empty().then_some(line)
}

/// How far the spaces and the comment behind `at` go.
fn comment_length(text: &str, at: usize) -> usize {
    let line = text
        .get(at..)
        .and_then(|rest| rest.split('\n').next())
        .unwrap_or_default();

    if line.trim().is_empty() || line.trim_start().starts_with('#') {
        line.len()
    } else {
        0
    }
}

fn range_of(node: &rnix::SyntaxNode) -> Range<usize> {
    node.text_range().into()
}

#[cfg(test)]
mod tests;
