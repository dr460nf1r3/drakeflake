use std::collections::BTreeMap;

use drakeflake_render::{HostName, render_attr_name, render_relative_path, render_string};

use crate::option::{Lines, RenderedValue};

const INDENT: &str = "  ";
/// Settings inside `config = lib.mkMerge [ { … } ]` sit three levels deep.
const MERGED_DEPTH: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Setting {
    pub path: Vec<String>,
    pub value: RenderedValue,
}

#[derive(Debug, Default)]
pub struct Body {
    /// Definitions in a `let` before the module.
    pub bindings: Vec<String>,
    pub imports: Vec<String>,
    /// Imports that are expressions.
    pub modules: Vec<String>,
    pub preamble: Vec<String>,
    /// The module takes the inputs of the flake as an argument.
    pub takes_inputs: bool,
    pub shared: Vec<Setting>,
    pub hosts: BTreeMap<HostName, Vec<Setting>>,
}

fn attrpath(parts: &[String]) -> String {
    parts
        .iter()
        .map(|part| render_attr_name(part))
        .collect::<Vec<_>>()
        .join(".")
}

fn assignment(indent: &str, path: &[String], value: &RenderedValue) -> String {
    let text = match value.lines {
        Lines::Verbatim => value.text.clone(),
        Lines::Indented => value.text.replace('\n', &format!("\n{indent}")),
    };

    format!("{indent}{} = {text};", attrpath(path))
}

fn common_prefix(group: &[(&[String], &RenderedValue)]) -> usize {
    let Some(((first, _), rest)) = group.split_first() else {
        return 0;
    };

    if rest.is_empty() {
        return 0;
    }

    let mut len = 0;

    while let Some(component) = first.get(len)
        && group
            .iter()
            .all(|(path, _)| path.len() > len + 1 && path.get(len) == Some(component))
    {
        len += 1;
    }

    len
}

fn tree(items: &[(&[String], &RenderedValue)], depth: usize, out: &mut Vec<String>) {
    let indent = INDENT.repeat(depth);
    let mut rest = items;

    while let Some(((first, _), _)) = rest.split_first() {
        let head = first.first();
        let count = rest
            .iter()
            .take_while(|(path, _)| path.first() == head)
            .count();

        let (group, tail) = rest.split_at(count);
        rest = tail;

        let prefix = common_prefix(group);

        if prefix == 0 {
            out.extend(
                group
                    .iter()
                    .map(|(path, value)| assignment(&indent, path, value)),
            );
            continue;
        }

        let inner: Vec<(&[String], &RenderedValue)> = group
            .iter()
            .map(|(path, value)| (path.get(prefix..).unwrap_or_default(), *value))
            .collect();

        out.push(format!(
            "{indent}{} = {{",
            attrpath(first.get(..prefix).unwrap_or_default())
        ));
        tree(&inner, depth + 1, out);
        out.push(format!("{indent}}};"));
    }
}

fn settings_lines(settings: &[Setting], depth: usize) -> Vec<String> {
    let mut items: Vec<(&[String], &RenderedValue)> = settings
        .iter()
        .map(|setting| (setting.path.as_slice(), &setting.value))
        .collect();

    items.sort_by(|left, right| left.0.cmp(right.0));

    let mut out = Vec::new();
    tree(&items, depth, &mut out);
    out
}

/// Nix refuses to set a path twice, or below an expression, in one attribute set.
/// Each layer becomes a set of its own, and the module system merges them.
fn layers(settings: &[Setting]) -> Vec<Vec<Setting>> {
    let mut sorted: Vec<&Setting> = settings.iter().collect();
    sorted.sort_by(|left, right| left.path.cmp(&right.path));

    let mut layers: Vec<Vec<Setting>> = Vec::new();

    for (index, setting) in sorted.iter().enumerate() {
        let depth = sorted
            .iter()
            .take(index)
            .filter(|above| setting.path.starts_with(&above.path))
            .count();

        if layers.len() <= depth {
            layers.resize_with(depth + 1, Vec::new);
        }

        if let Some(layer) = layers.get_mut(depth) {
            layer.push((*setting).clone());
        }
    }

    layers
}

#[must_use = "the condition is only built as text"]
pub fn host_condition(host: &str) -> String {
    format!("config.networking.hostName == {}", render_string(host))
}

fn merged_lines(body: &Body, shared: &[Vec<Setting>]) -> Vec<String> {
    let block = INDENT.repeat(MERGED_DEPTH - 1);
    let inner = INDENT.repeat(MERGED_DEPTH);
    let mut lines = vec![format!("{INDENT}config = lib.mkMerge [")];

    let (first, others) = shared.split_first().unzip();

    if !body.preamble.is_empty() || first.is_some() {
        lines.push(format!("{block}{{"));
        lines.extend(body.preamble.iter().map(|line| format!("{inner}{line}")));
        lines.extend(settings_lines(
            first.map_or(&[], Vec::as_slice),
            MERGED_DEPTH,
        ));
        lines.push(format!("{block}}}"));
    }

    for layer in others.unwrap_or_default() {
        lines.push(format!("{block}{{"));
        lines.extend(settings_lines(layer, MERGED_DEPTH));
        lines.push(format!("{block}}}"));
    }

    for (host, settings) in &body.hosts {
        for layer in layers(settings) {
            lines.push(format!(
                "{block}(lib.mkIf ({}) {{",
                host_condition(host.as_str())
            ));
            lines.extend(settings_lines(&layer, MERGED_DEPTH));
            lines.push(format!("{block}}})"));
        }
    }

    lines.push(format!("{INDENT}];"));
    lines
}

#[must_use = "the module is only rendered, nothing is written"]
pub fn module_text(header: &str, body: &Body) -> String {
    let mut lines = Vec::new();

    if !body.imports.is_empty() || !body.modules.is_empty() {
        lines.push(format!("{INDENT}imports = ["));
        lines.extend(
            body.imports
                .iter()
                .map(|path| format!("{INDENT}{INDENT}{}", render_relative_path(path))),
        );
        lines.extend(
            body.modules
                .iter()
                .map(|expression| format!("{INDENT}{INDENT}{expression}")),
        );
        lines.push(format!("{INDENT}];"));
    }

    let shared = layers(&body.shared);

    let mut definitions = if body.hosts.is_empty() && shared.len() <= 1 {
        let mut plain: Vec<String> = body
            .preamble
            .iter()
            .map(|line| format!("{INDENT}{line}"))
            .collect();

        plain.extend(settings_lines(&body.shared, 1));
        plain
    } else {
        merged_lines(body, &shared)
    };

    if !lines.is_empty() && !definitions.is_empty() {
        lines.push(String::new());
    }

    lines.append(&mut definitions);

    let bindings = if body.bindings.is_empty() {
        String::new()
    } else {
        format!("let\n{}\nin\n", body.bindings.join("\n"))
    };

    let inputs = if body.takes_inputs { "inputs, " } else { "" };

    format!(
        "{header}{{ config, {inputs}lib, pkgs, ... }}:\n{bindings}{{\n{}\n}}\n",
        lines.join("\n")
    )
}

#[cfg(test)]
mod tests;
