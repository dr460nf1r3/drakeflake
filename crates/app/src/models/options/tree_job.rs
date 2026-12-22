//! Built off the GUI thread because 25 000 nodes froze the window.

use std::collections::HashMap;
use std::sync::Arc;

use drakeflake_render::OptionName;
use drakeflake_store::{OptionIndex, OptionTree, ValueSnapshot};
use serde_json::Value;

use super::OptionModel;
use super::rows::RowValues;
use super::tree::TreeBuild;
use crate::hub::{EvalError, OptionsMsg};

pub(super) struct TreeInput {
    pub(super) index: Arc<OptionIndex>,
    pub(super) snapshot: Option<Arc<ValueSnapshot>>,
    pub(super) evaluated: HashMap<OptionName, Result<Value, EvalError>>,
}

impl OptionModel {
    pub(super) fn start_tree_build(&mut self) {
        self.tree.generation = self.tree.generation.next();
        let number = self.tree.generation;
        self.tree.build = TreeBuild::Building(number);

        let input = TreeInput {
            index: Arc::clone(&self.index),
            snapshot: self.snapshot.clone(),
            evaluated: self.evaluated.clone(),
        };

        let view = self.view;

        self.hub.spawn_background("option-tree", move |hub, _| {
            let started = std::time::Instant::now();
            let tree = build_tree(&input);
            log::debug!(
                "{view:?}: {} tree nodes in {:?} (build {number})",
                tree.len(),
                started.elapsed()
            );

            view.mailbox(hub.mail()).post(OptionsMsg::TreeBuilt {
                number,
                tree: Arc::new(tree),
            });
        });

        self.bump();
    }
}

fn build_tree(input: &TreeInput) -> OptionTree {
    let values = RowValues {
        snapshot: input.snapshot.as_deref(),
        evaluated: &input.evaluated,
    };

    OptionTree::build(&input.index, |info| values.text_for(info))
}
