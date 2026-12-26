use core::cmp::Reverse;
use std::collections::HashSet;
use std::path::Path;

use drakeflake_closure::{BUILD_LOGS, Closure, Origin, Package, has_log};
use qtbridge::QModelItem;
use serde_json::{Value, json};

use super::DependenciesModel;
use super::tree::Branch;
use crate::models::installed::rows::origin_kind;
use crate::models::{count_i32, replace_rows};

/// The search narrows it down.
const FOUND: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq, QModelItem)]
pub struct DependencyRow {
    /// Empty for the row that stands for the children which are not listed yet.
    pub path: String,
    pub name: String,
    pub version: String,
    pub output: String,
    pub size: i64,
    pub freed: i64,
    /// The system itself, which nothing can free.
    pub system: bool,
    pub depth: i32,
    pub open: bool,
    /// How many packages come after it, or are not listed yet.
    pub next: i32,
    /// An earlier row has the same package.
    pub again: bool,
    pub origin: String,
    pub unit: String,
    /// Empty until it was asked for, `asking`, `found` or `failed`.
    pub evidence: String,
    pub evidence_text: String,
}

/// What a row is built from, for all rows of one tree.
struct Builder<'a> {
    model: &'a DependenciesModel,
    closure: &'a Closure,
    only: Option<HashSet<&'a str>>,
    seen: HashSet<&'a str>,
    rows: Vec<DependencyRow>,
}

impl DependenciesModel {
    pub(super) fn refresh(&mut self) {
        let rows = self.build_rows();
        replace_rows(self, rows);
        self.bump();
    }

    fn build_rows(&self) -> Vec<DependencyRow> {
        let Some((closure, start)) = self.closure().zip(self.start.as_ref()) else {
            return Vec::new();
        };

        let mut builder = Builder {
            model: self,
            closure,
            only: self
                .target
                .as_ref()
                .map(|target| closure.between(start, target, self.way)),
            seen: HashSet::new(),
            rows: Vec::new(),
        };

        if let Some(package) = closure.package(start) {
            builder.add(package, None, &self.top, 0);
        }

        builder.rows
    }

    pub(super) fn uses_value(&self, path: &str) -> Value {
        let node = self.closure().and_then(|closure| closure.node(path));

        json!({
            "option": node
                .as_ref()
                .and_then(|node| node.origin.as_ref()?.option())
                .unwrap_or_default(),
            "listed": node.as_ref().is_some_and(|node| node.listed),
            "has_log": node.is_some_and(|node| has_log(node.package, Path::new(BUILD_LOGS))),
        })
    }

    pub(super) fn search_value(&self, query: &str) -> Value {
        let words: Vec<String> = query.split_whitespace().map(str::to_lowercase).collect();

        let mut found: Vec<&Package> = self
            .closure()
            .zip(self.start.as_ref())
            .into_iter()
            .flat_map(|(closure, start)| closure.reached(start, self.way))
            .filter(|package| {
                let path = package.path.to_lowercase();
                words.iter().all(|word| path.contains(word))
            })
            .collect();

        found.sort_by_key(|package| (Reverse(package.freed), &package.path));

        json!({
            "matches": found.len(),
            "rows": found.iter().take(FOUND).map(|package| found_json(package)).collect::<Vec<_>>(),
        })
    }
}

impl<'a> Builder<'a> {
    fn add(&mut self, package: &'a Package, parent: Option<&str>, above: &Branch, depth: i32) {
        let children = self.children(&package.path);
        let open = above.open.get(&package.path);

        let mut row = DependencyRow {
            depth,
            open: open.is_some() && !children.is_empty(),
            next: count_i32(children.len()),
            again: !self.seen.insert(&package.path),
            ..self.row(package)
        };

        if let Some(parent) = parent {
            (row.evidence, row.evidence_text) = self.evidence(parent, &package.path);
        }

        self.rows.push(row);

        let Some(branch) = open else {
            return;
        };

        let rest = children.len().saturating_sub(branch.shown);

        for child in children.into_iter().take(branch.shown) {
            self.add(child, Some(&package.path), branch, depth + 1);
        }

        if rest > 0 {
            self.rows.push(DependencyRow {
                depth: depth + 1,
                next: count_i32(rest),
                ..DependencyRow::default()
            });
        }
    }

    fn children(&self, path: &str) -> Vec<&'a Package> {
        let mut children = self.closure.next(path, self.model.way);

        if let Some(only) = &self.only {
            children.retain(|child| only.contains(child.path.as_str()));
        }

        children
    }

    fn row(&self, package: &Package) -> DependencyRow {
        let node = self.closure.node(&package.path);
        let origin = node.as_ref().and_then(|node| node.origin.as_ref());

        DependencyRow {
            path: package.path.clone(),
            name: package.name.name.clone(),
            version: package.name.version.clone(),
            output: package.name.output.clone(),
            size: bytes(package.size),
            freed: bytes(package.freed),
            system: package.system,
            origin: origin.map(origin_kind).unwrap_or_default().to_owned(),
            unit: match origin {
                Some(Origin::Unit(unit)) => unit.clone(),
                _ => String::new(),
            },
            ..DependencyRow::default()
        }
    }

    fn evidence(&self, parent: &str, path: &str) -> (String, String) {
        let pair = self.model.pair(parent, path);

        let (state, text) = match self.model.evidence.get(&pair) {
            _ if self.model.asked.as_ref() == Some(&pair) => ("asking", ""),
            Some(Ok(text)) => ("found", text.as_str()),
            Some(Err(error)) => ("failed", error.as_str()),
            None => ("", ""),
        };

        (state.to_owned(), text.to_owned())
    }
}

fn found_json(package: &Package) -> Value {
    json!({
        "path": package.path,
        "name": package.name.name,
        "version": package.name.version,
        "output": package.name.output,
        "freed": package.freed,
        "system": package.system,
    })
}

fn bytes(size: u64) -> i64 {
    i64::try_from(size).unwrap_or(i64::MAX)
}
