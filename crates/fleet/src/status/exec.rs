use std::collections::BTreeMap;

use super::facts::clean;
use super::{Escalation, MARK, NodeStatus, Reach};
use crate::checks::NodeName;
use crate::exec::{FAILED, SUCCEEDED, UNREACHABLE};

/// Output kept per node. A node that prints more is cut, since its output is untrusted.
const MAX_NODE_BYTES: usize = 64 * 1024;
/// The script's last line. Without it the run was cut, so its sections are not the whole status.
const END_MARK: &str = "@@drakeflake end";

/// The text colmena printed for each selected node, without its `<node> | ` prefix. Tracing
/// lines and the end-of-run summary carry no selected node name, so they are left out.
#[must_use = "the lines are only collected"]
pub fn nodes_in<'a>(stderr: &'a str, selected: &[NodeName]) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut nodes: BTreeMap<&str, (usize, Vec<&str>)> = BTreeMap::new();

    for line in stderr.lines() {
        let Some((label, text)) = labelled(line) else {
            continue;
        };

        if !selected.iter().any(|name| name.as_str() == label) {
            continue;
        }

        let (bytes, lines) = nodes.entry(label).or_default();
        *bytes += text.len();

        if *bytes <= MAX_NODE_BYTES {
            lines.push(text);
        }
    }

    nodes
        .into_iter()
        .map(|(name, (_, lines))| (name, lines))
        .collect()
}

/// colmena's plain `--verbose` line `<label right-aligned> | <text>` split into label and text.
pub fn labelled(line: &str) -> Option<(&str, &str)> {
    let (label, rest) = line.trim_start().split_once(' ')?;

    if rest == "|" {
        Some((label, ""))
    } else {
        rest.strip_prefix("| ").map(|text| (label, text))
    }
}

/// What one node's lines say. No lines at all means it did not answer before the timeout.
#[must_use = "only reads the lines"]
pub fn reach_of(lines: &[&str]) -> Reach {
    let failure = lines.iter().rev().find(|line| line.starts_with(FAILED));

    if lines
        .iter()
        .any(|line| *line == END_MARK || line.trim() == SUCCEEDED)
        && let Some(status) = NodeStatus::from_lines(lines.iter().copied())
    {
        return Reach::Online(Box::new(status));
    }

    let detail = lines
        .iter()
        .rev()
        .map(|line| line.trim())
        .find(|line| {
            !line.is_empty()
                && !line.starts_with(FAILED)
                && !line.starts_with(MARK)
                && *line != SUCCEEDED
        })
        .and_then(clean);

    let unreachable = lines.is_empty() || failure.is_some_and(|line| line.trim() == UNREACHABLE);

    if unreachable {
        return Reach::Offline(detail);
    }

    let escalation = if lines
        .iter()
        .any(|line| line.trim_start().starts_with("sudo:"))
    {
        Escalation::Refused
    } else {
        Escalation::NotInvolved
    };

    Reach::Failed(escalation, detail)
}

#[cfg(test)]
mod tests;
