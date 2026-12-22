use std::collections::BTreeSet;

use drakeflake_scan::{EntryKind, ScanNode, child_path};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EphemeralRow {
    pub path: String,
    pub name: String,
    pub kind: EntryKind,
    pub size: u64,
    pub files: u64,
    pub depth: usize,
    pub expandable: bool,
    pub expanded: bool,
    pub hidden: u64,
    pub denied: bool,
}

pub fn find<'a>(root: &'a ScanNode, path: &str) -> Option<&'a ScanNode> {
    path.split('/')
        .filter(|part| !part.is_empty())
        .try_fold(root, |node, part| {
            node.children.iter().find(|child| child.name == part)
        })
}

pub fn rows(base: &ScanNode, base_path: &str, expanded: &BTreeSet<String>) -> Vec<EphemeralRow> {
    let mut rows = Vec::new();
    push_rows(&mut rows, base, base_path, 0, expanded);
    rows
}

fn push_rows(
    rows: &mut Vec<EphemeralRow>,
    node: &ScanNode,
    path: &str,
    depth: usize,
    expanded: &BTreeSet<String>,
) {
    for child in &node.children {
        let at = child_path(path, &child.name);
        let open = expanded.contains(&at);

        rows.push(EphemeralRow {
            name: child.name.clone(),
            kind: child.kind,
            size: child.size,
            files: child.files,
            depth,
            expandable: !child.children.is_empty(),
            expanded: open,
            hidden: child.hidden,
            denied: child.denied,
            path: at.clone(),
        });

        if open {
            push_rows(rows, child, &at, depth + 1, expanded);
        }
    }
}
