//! Built off the GUI thread because 25 000 nodes froze the window.

use std::collections::HashMap;
use std::sync::Arc;

use drakeflake_render::OptionName;
use drakeflake_store::{OptionDecl, OptionIndex, OptionText, OptionTree, ValueSnapshot};
use serde_json::Value;

use super::rows::{HOME_AREA_PART, RowValues};
use super::tree::TreeBuild;
use super::{OptionModel, View};
use crate::hub::{EvalError, OptionsMsg};

pub(super) struct TreeInput {
    pub(super) index: Arc<OptionIndex>,
    pub(super) snapshot: Option<Arc<ValueSnapshot>>,
    pub(super) evaluated: HashMap<OptionName, Result<Value, EvalError>>,
    pub(super) filter: Filter,
}

/// What the page hides.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Filter {
    pub(super) view: View,
    pub(super) namespace: String,
    pub(super) only_user: bool,
    pub(super) show_templated: bool,
}

impl Filter {
    pub(super) fn keeps(&self, info: &OptionDecl, values: &RowValues<'_>) -> bool {
        (self.show_templated || !info.templated)
            && (self.namespace.is_empty() || self.view.namespace_of(info) == self.namespace)
            && (!self.only_user || values.is_user_set(&info.name))
    }

    pub(super) const fn is_narrow(&self) -> bool {
        self.only_user || !self.namespace.is_empty()
    }
}

impl OptionModel {
    pub(super) fn filter(&self) -> Filter {
        Filter {
            view: self.view,
            namespace: self.namespace.clone(),
            only_user: self.only_user,
            show_templated: self.show_templated,
        }
    }

    pub(super) fn start_tree_build(&mut self) {
        self.tree.generation = self.tree.generation.next();
        let number = self.tree.generation;
        self.tree.build = TreeBuild::Building(number);

        let input = TreeInput {
            index: Arc::clone(&self.index),
            snapshot: self.snapshot.clone(),
            evaluated: self.evaluated.clone(),
            filter: self.filter(),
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

    let tree = OptionTree::build(
        &input.index,
        |info| input.filter.keeps(info, &values),
        |info| OptionText {
            has_entries: input.index.entry_parent(info.name.as_str()).is_some(),
            ..values.text_for(info)
        },
    );

    if input.filter.view == View::HomeTree {
        tree.below(HOME_AREA_PART)
    } else {
        tree
    }
}
