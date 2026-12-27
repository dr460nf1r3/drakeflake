use std::collections::HashMap;

use drakeflake_render::{OptionName, attr_separators};
use drakeflake_store::{OptionDecl, OptionText, TreeNode, ValueSnapshot};
use drakeflake_validate::{ERROR_KEY, OptionType, display_value};
use qtbridge::{QListModelBase as _, QModelItem};
use serde_json::Value;

use super::entries::in_entry;
use super::{OptionModel, View};
use crate::hub::{EvalError, NIX_STORE};
use crate::models::vec_model::match_rows;
use crate::models::{PAGE_SIZE, TopResult, count_i32, one_line, replace_rows};

const VALUE_WIDTH: usize = 300;
const SUMMARY_WIDTH: usize = 600;
pub(super) const HOME_AREA_PART: usize = 3;

#[expect(
    clippy::struct_excessive_bools,
    reason = "each field is a role of the QML list models"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq, QModelItem, serde::Serialize)]
pub struct OptionRow {
    pub name: String,
    pub summary: String,
    pub type_name: String,
    pub kind: String,
    pub value: String,
    pub set_by: String,
    pub read_only: bool,
    pub defined_in: String,
    pub label: String,
    pub depth: i32,
    pub is_option: bool,
    pub has_children: bool,
    pub option_count: i32,
    pub open: bool,
    pub has_entries: bool,
}

#[derive(serde::Serialize)]
pub(super) struct TopOptions {
    #[serde(flatten)]
    pub(super) found: TopResult<OptionRow>,
    /// The rows hold only some of the words.
    any_word: bool,
}

pub(super) struct RowValues<'a> {
    pub(super) snapshot: Option<&'a ValueSnapshot>,
    pub(super) evaluated: &'a HashMap<OptionName, Result<Value, EvalError>>,
}

impl<'a> RowValues<'a> {
    pub(super) fn snapshot_value(&self, name: &OptionName) -> Option<&'a Value> {
        self.snapshot?.value(name)
    }

    pub(super) fn is_user_set(&self, name: &OptionName) -> bool {
        self.snapshot
            .is_some_and(|snapshot| snapshot.is_user_set(name))
    }

    pub(super) fn set_by(&self, name: &OptionName) -> &'static str {
        if self.is_user_set(name) {
            "user"
        } else if self
            .snapshot
            .is_some_and(|snapshot| snapshot.is_module_set(name))
        {
            "module"
        } else {
            ""
        }
    }

    pub(super) fn user_files(&self, name: &OptionName) -> &'a [String] {
        self.snapshot
            .map_or(&[], |snapshot| snapshot.user_files(name))
    }

    pub(super) fn current_value(&self, name: &OptionName) -> Option<&Value> {
        match self.evaluated.get(name) {
            Some(Ok(value)) => Some(value),
            Some(Err(_)) => None,
            None => self.snapshot_value(name),
        }
    }

    pub(super) fn value_text(&self, info: &OptionDecl) -> String {
        let undefined = self.snapshot.is_some()
            && self.set_by(&info.name).is_empty()
            && !self.evaluated.contains_key(&info.name);

        match self.current_value(&info.name) {
            Some(value) if !is_error(value) => one_line(&display_value(value), VALUE_WIDTH),
            None if undefined => info
                .default_text
                .as_deref()
                .map(|text| one_line(text, VALUE_WIDTH))
                .unwrap_or_default(),
            _ => String::new(),
        }
    }

    pub(super) fn text_for(&self, info: &OptionDecl) -> OptionText {
        OptionText {
            summary: one_line(&info.summary(), SUMMARY_WIDTH),
            type_name: info.type_name.clone(),
            kind: OptionType::from(info.type_name.as_str()).kind(),
            value: self.value_text(info),
            set_by: self.set_by(&info.name),
            read_only: info.read_only || info.templated,
            defined_in: match self.user_files(&info.name) {
                [] => String::new(),
                [only] => short_path(only).to_owned(),
                [first, rest @ ..] => format!("{} (+{})", short_path(first), rest.len()),
            },
            has_entries: false,
        }
    }

    pub(super) fn row_for(&self, info: &OptionDecl) -> OptionRow {
        OptionRow::with_text(info.name.to_string(), self.text_for(info))
    }
}

impl OptionRow {
    fn with_text(name: String, text: OptionText) -> Self {
        let OptionText {
            summary,
            type_name,
            kind,
            value,
            set_by,
            read_only,
            defined_in,
            has_entries,
        } = text;

        Self {
            name,
            summary,
            type_name,
            kind: kind.to_owned(),
            value,
            set_by: set_by.to_owned(),
            read_only,
            defined_in,
            has_entries,
            ..Self::default()
        }
    }
}

impl From<TreeNode> for OptionRow {
    fn from(node: TreeNode) -> Self {
        let TreeNode { shape, text } = node;

        Self {
            label: shape.label,
            depth: count_i32(shape.depth),
            is_option: shape.is_option,
            has_children: shape.has_children,
            option_count: count_i32(shape.option_count),
            open: true,
            ..Self::with_text(shape.path, text)
        }
    }
}

impl View {
    pub(super) fn namespace_of(self, info: &OptionDecl) -> &str {
        match self {
            Self::Home | Self::HomeTree => attr_part(info.name.as_str()),
            Self::Search | Self::Configured | Self::Tree => info.namespace(),
        }
    }
}

impl OptionModel {
    pub(super) fn row_values(&self) -> RowValues<'_> {
        RowValues {
            snapshot: self.snapshot.as_deref(),
            evaluated: &self.evaluated,
        }
    }

    pub(super) fn value_text(&self, info: &OptionDecl) -> String {
        self.row_values().value_text(info)
    }

    pub(super) fn row_for(&self, info: &OptionDecl) -> OptionRow {
        OptionRow {
            has_entries: self.index.entry_parent(info.name.as_str()).is_some(),
            ..self.row_values().row_for(info)
        }
    }

    pub(super) fn top_matches(&self, query: &str, count: usize) -> TopOptions {
        if query.is_empty() {
            return TopOptions {
                found: TopResult::empty(),
                any_word: false,
            };
        }

        let only_user = self.view == View::Configured;
        let concrete = if only_user {
            Vec::new()
        } else {
            self.concrete_matches(query)
        };

        let (matches, any_word) = self.matches_of(query, &concrete, |info| {
            !info.templated && (!only_user || self.row_values().is_user_set(&info.name))
        });

        TopOptions {
            found: TopResult {
                total: concrete.len() + matches.len(),
                rows: self.rows_of(&concrete, &matches, 0, count),
            },
            any_word,
        }
    }

    pub(super) fn page(&self, skip: usize) -> Vec<OptionRow> {
        self.rows_of(&self.concrete, &self.matches, skip, PAGE_SIZE)
    }

    /// The names of real entries come before the matches in the index.
    fn rows_of(
        &self,
        concrete: &[OptionDecl],
        matches: &[usize],
        skip: usize,
        take: usize,
    ) -> Vec<OptionRow> {
        let mut rows: Vec<OptionRow> = concrete
            .iter()
            .skip(skip)
            .take(take)
            .map(|info| self.row_for(info))
            .collect();

        rows.extend(match_rows(
            matches,
            skip.saturating_sub(concrete.len()),
            take - rows.len(),
            |position| self.index.entry(position).map(|info| self.row_for(info)),
        ));

        rows
    }

    fn concrete_matches(&self, query: &str) -> Vec<OptionDecl> {
        let prefix = self.name_prefix();
        let typed = if query.starts_with(prefix) {
            query.to_owned()
        } else {
            format!("{prefix}{query}")
        };

        self.index
            .completions(&typed)
            .take(PAGE_SIZE)
            .map(|(name, option)| in_entry(name, option))
            .collect()
    }

    /// The part of every name that the page leaves out. Only Home Manager names have one.
    pub(super) fn name_prefix(&self) -> &str {
        if !matches!(self.view, View::Home | View::HomeTree) {
            return "";
        }

        self.index
            .entry(0)
            .map(|option| option.name.as_str())
            .and_then(|name| name.get(..=attr_separators(name).nth(HOME_AREA_PART - 1)?))
            .unwrap_or_default()
    }

    pub(super) fn refresh(&mut self) {
        if self.view.is_tree() {
            self.refresh_tree();
            return;
        }

        let view = self.view;
        let started = std::time::Instant::now();
        let values = self.row_values();

        let mut concrete = if self.only_user {
            Vec::new()
        } else {
            self.concrete_matches(self.query.trim())
        };

        concrete
            .retain(|info| self.namespace.is_empty() || view.namespace_of(info) == self.namespace);

        let filter = self.filter();
        let (matches, any_word) =
            self.matches_of(&self.query, &concrete, |info| filter.keeps(info, &values));

        self.concrete = concrete;
        self.matches = matches;
        self.any_word = any_word;

        log::debug!(
            "{view:?} options: matched {} of {} in {:?}",
            self.matches.len(),
            self.index.len(),
            started.elapsed()
        );
        let rows = self.page(0);
        replace_rows(self, rows);
        self.bump();
    }

    pub(super) fn refresh_values(&mut self) {
        if self.view.is_tree() {
            self.update_tree_values();
            return;
        }

        let updated: Vec<OptionRow> = self
            .rows
            .iter()
            .map(|row| {
                self.declaration(&row.name.as_str().into())
                    .map_or_else(|| row.clone(), |info| self.row_for(&info))
            })
            .collect();

        for (position, row) in updated.into_iter().enumerate() {
            if self.rows.get(position) != Some(&row) {
                self.set(position, row);
            }
        }

        self.bump();
    }
}

pub(super) fn short_path(path: &str) -> &str {
    path.strip_prefix(NIX_STORE)
        .and_then(|rest| rest.strip_prefix('/'))
        .and_then(|rest| rest.split_once('/'))
        .map_or(path, |(_, relative)| relative)
}

/// The raw text of part `HOME_AREA_PART` of an option name, quotes included.
fn attr_part(name: &str) -> &str {
    let mut separators = attr_separators(name).skip(HOME_AREA_PART - 1);
    let Some(dot) = separators.next() else {
        return "";
    };

    let end = separators.next().unwrap_or(name.len());

    name.get(dot + 1..end).unwrap_or_default()
}

pub(super) fn is_error(value: &Value) -> bool {
    value.get(ERROR_KEY).is_some()
}
