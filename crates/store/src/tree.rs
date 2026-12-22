//! The option tree is built off the GUI thread because 25 000 nodes froze the window.

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use drakeflake_render::{OptionName, attr_separators, split_option_name};

use crate::{OptionDecl, OptionIndex};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeShape {
    pub path: String,
    pub label: String,
    pub depth: usize,
    pub is_option: bool,
    pub has_children: bool,
    pub option_count: usize,
}

/// What the option list shows for an option. Folders leave it empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OptionText {
    pub summary: String,
    pub type_name: String,
    pub kind: String,
    pub value: String,
    pub user_set: bool,
    pub read_only: bool,
    pub defined_in: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TreeNode {
    pub shape: TreeShape,
    pub text: OptionText,
}

#[derive(Clone, Debug, Default)]
pub struct OptionTree {
    pub nodes: Vec<TreeNode>,
    pub positions: HashMap<OptionName, usize>,
}

impl OptionTree {
    /// Every option that is not templated, depth first, with its folders.
    pub fn build(index: &OptionIndex, text: impl Fn(&OptionDecl) -> OptionText) -> Self {
        let names: Vec<&str> = index
            .search("", |info| !info.templated)
            .into_iter()
            .filter_map(|position| index.entry(position))
            .map(|info| info.name.as_str())
            .collect();

        let nodes: Vec<TreeNode> = tree_shape(&names)
            .into_iter()
            .map(|shape| {
                let info = shape
                    .is_option
                    .then(|| index.get(&OptionName::from(&shape.path)))
                    .flatten();

                TreeNode {
                    text: info.map(&text).unwrap_or_default(),
                    shape,
                }
            })
            .collect();

        let positions = nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| node.shape.is_option)
            .map(|(position, node)| (OptionName::from(&node.shape.path), position))
            .collect();

        Self { nodes, positions }
    }
}

#[must_use = "the shape is only computed"]
pub fn tree_shape(names: &[&str]) -> Vec<TreeShape> {
    let known: HashSet<&str> = names.iter().copied().collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut kids: HashSet<&str> = HashSet::new();
    let mut paths: BTreeSet<&str> = BTreeSet::new();
    for name in names {
        for index in attr_separators(name) {
            let Some(folder) = name.get(..index) else {
                continue;
            };

            *counts.entry(folder).or_default() += 1;
            kids.insert(folder);
            paths.insert(folder);
        }

        *counts.entry(name).or_default() += 1;
        paths.insert(name);
    }

    // A raw string sort would put `a-b` between `a` and its child `a.x`.
    let mut paths: Vec<&str> = paths.into_iter().collect();
    paths.sort_by_cached_key(|path| segments(path));

    paths
        .into_iter()
        .map(|path| TreeShape {
            path: path.to_owned(),
            label: split_option_name(path).pop().unwrap_or_default(),
            depth: attr_separators(path).len(),
            is_option: known.contains(path),
            has_children: kids.contains(path),
            option_count: counts.get(path).copied().unwrap_or(0),
        })
        .collect()
}

fn segments(path: &str) -> Vec<&str> {
    let mut start = 0;
    let mut parts: Vec<&str> = attr_separators(path)
        .into_iter()
        .filter_map(|dot| {
            let part = path.get(start..dot);
            start = dot + 1;
            part
        })
        .collect();

    parts.extend(path.get(start..));
    parts
}
