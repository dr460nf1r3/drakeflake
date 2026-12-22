use std::sync::LazyLock;

use regex::Regex;
use tree_sitter::Point;

use crate::finding::Finding;
use crate::pattern::re;
use crate::rule::Rule;
use crate::source::{Kind, Source, Unit, looks_like_code};

static CODE_REGION: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?s)```.*?(```|\z)|@example.*?(\n\s*@\w|\z)|`[^`\n]*`|&#?\w+;"));

pub fn check(source: &Source<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();

    for unit in source.units() {
        let text = unit.text();
        if unit.kind() == Kind::Line && looks_like_code(source.lang, &text) {
            continue;
        }

        let mut masked = vec![false; text.len()];
        for region in CODE_REGION.find_iter(&text) {
            if let Some(bytes) = masked.get_mut(region.range()) {
                bytes.fill(true);
            }
        }

        for (offset, _) in text.match_indices(';') {
            if masked.get(offset).copied().unwrap_or(true) {
                continue;
            }

            findings.push(
                Finding::new(
                    position(&unit, offset),
                    Rule::Semicolon,
                    "Semicolon in comment prose.".to_owned(),
                )
                .fix("End the sentence and start a new one, or use a comma or \"and\". Drop the second clause if the code already says it."),
            );
        }
    }

    findings
}

fn position(unit: &Unit<'_, '_>, offset: usize) -> Point {
    let mut start = 0;

    for line in unit.lines() {
        let end = start + line.text.len();
        if offset <= end {
            return Point::new(line.at.row, line.at.column + offset - start);
        }

        start = end + 1;
    }

    unit.start()
}
