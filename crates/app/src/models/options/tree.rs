//! Tree View rows, built in Rust: converting the whole tree (about 25 000 rows) to JavaScript on every fold would be too slow.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use drakeflake_render::OptionName;
use drakeflake_store::OptionTree;
use qtbridge::QListModelBase as _;

use super::OptionModel;
use super::rows::OptionRow;
use crate::hub::TreeNumber;

/// Built only once its page shows it, so startup does not pay for it.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum TreeBuild {
    #[default]
    Unseen,
    Stale,
    Building(TreeNumber),
    Shown,
}

#[derive(Default)]
pub(super) struct TreeState {
    pub(super) nodes: Vec<OptionRow>,
    pub(super) positions: HashMap<OptionName, usize>,
    /// Visible tree rows by option name, rebuilt whenever folders open or close.
    pub(super) shown_rows: HashMap<OptionName, usize>,
    pub(super) collapsed: HashSet<String>,
    /// Whether the shown tree is only a part, which opens at once. A whole one starts folded.
    pub(super) narrow: Option<bool>,
    pub(super) build: TreeBuild,
    pub(super) generation: TreeNumber,
    pub(super) changed_values: Vec<OptionName>,
}

impl OptionModel {
    pub(super) fn refresh_tree(&mut self) {
        match self.tree.build {
            TreeBuild::Shown | TreeBuild::Building(_) => self.start_tree_build(),
            TreeBuild::Unseen | TreeBuild::Stale => self.tree.build = TreeBuild::Stale,
        }
    }

    pub(super) fn show_first_time(&mut self) {
        if !self.view.is_tree() {
            return;
        }

        match self.tree.build {
            TreeBuild::Stale => self.start_tree_build(),
            TreeBuild::Unseen => self.tree.build = TreeBuild::Shown,
            TreeBuild::Building(_) | TreeBuild::Shown => {}
        }
    }

    /// Values evaluated while the build ran are missing from it.
    pub(super) fn apply_built_tree(&mut self, number: TreeNumber, tree: Arc<OptionTree>) {
        if self.tree.build != TreeBuild::Building(number) {
            log::debug!("{:?}: tree build {number} superseded", self.view);
            return;
        }

        let (nodes, positions) = Arc::unwrap_or_clone(tree).into_parts();
        self.tree.build = TreeBuild::Shown;
        self.tree.nodes = nodes.into_iter().map(OptionRow::from).collect();
        self.tree.positions = positions;

        let narrow = self.filter().is_narrow();

        if self.tree.narrow != Some(narrow) {
            self.tree.narrow = Some(narrow);
            self.tree.collapsed = if narrow {
                HashSet::new()
            } else {
                self.top_folders().collect()
            };
        }

        self.tree.changed_values = self.evaluated.keys().cloned().collect();
        self.show_tree();
        self.update_tree_values();
    }

    pub(super) fn update_tree_values(&mut self) {
        for name in core::mem::take(&mut self.tree.changed_values) {
            let Some(&position) = self.tree.positions.get(&name) else {
                continue;
            };

            let Some(info) = self.index.get(name.as_str()) else {
                continue;
            };

            let value = self.value_text(info);
            let set_by = self.row_values().set_by(&name);
            let Some(node) = self.tree.nodes.get_mut(position) else {
                continue;
            };

            node.value = value;
            set_by.clone_into(&mut node.set_by);
            let node = node.clone();

            if let Some(&row) = self.tree.shown_rows.get(&name)
                && let Some(open) = self.rows.get(row).map(|shown| shown.open)
            {
                self.set(row, OptionRow { open, ..node });
            }
        }

        self.bump();
    }

    pub(super) fn show_tree(&mut self) {
        if !self.view.is_tree() {
            return;
        }

        // `reset_unnotified` swaps these in between the reset signals.
        self.next_rows = visible_nodes(&self.tree.nodes, &self.tree.collapsed);
        self.tree.shown_rows = self
            .next_rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.is_option)
            .map(|(position, row)| (OptionName::from(&row.name), position))
            .collect();
        self.reset();
        self.bump();
    }

    pub(super) fn top_folders(&self) -> impl Iterator<Item = String> + '_ {
        self.tree
            .nodes
            .iter()
            .filter(|node| node.depth == 0_i32 && node.has_children)
            .map(|node| node.name.clone())
    }
}

pub(super) fn visible_nodes(nodes: &[OptionRow], collapsed: &HashSet<String>) -> Vec<OptionRow> {
    let mut hidden_below: Option<&str> = None;
    let mut visible = Vec::new();

    for node in nodes {
        if let Some(folder) = hidden_below
            && node
                .name
                .strip_prefix(folder)
                .is_some_and(|rest| rest.starts_with('.'))
        {
            continue;
        }

        hidden_below = None;
        let open = !collapsed.contains(&node.name);
        if node.has_children && !open {
            hidden_below = Some(&node.name);
        }

        visible.push(OptionRow {
            open,
            ..node.clone()
        });
    }

    visible
}
