use std::sync::LazyLock;

use regex::Regex;

use super::excerpt;
use crate::finding::Finding;
use crate::pattern::re;
use crate::rule::Rule;
use crate::source::{Source, Unit};
use crate::words::WHY_WORDS;

static VARIANT: LazyLock<Regex> = LazyLock::new(|| re("`[^`]*`"));

pub fn check(source: &Source<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();

    for unit in source.units() {
        if !unit.kind().is_plain() {
            continue;
        }

        let text = unit.flat_text();
        if !VARIANT.is_match(&text) || WHY_WORDS.is_match(&text) {
            continue;
        }

        if !source.in_function_body(unit.first().node) {
            continue;
        }

        if !labels_the_arm_below(source, &unit, &text) {
            continue;
        }

        findings.push(Finding::new(
            unit.start(),
            Rule::VariantLabel,
            format!(
                "Comment \"{}\" labels a variant the arm names.",
                excerpt(&text)
            ),
            "Delete it, or rewrite to the reason the variant needs special handling.",
        ));
    }

    findings
}

/// A backticked name the arm does not spell is a term the comment explains, not a label.
fn labels_the_arm_below(source: &Source<'_>, unit: &Unit<'_, '_>, text: &str) -> bool {
    let row = unit.last().end.row + 1;
    let line = source.line(row);
    let trimmed = line.trim_start();

    !trimmed.starts_with("//")
        && trimmed.contains("=>")
        && VARIANT
            .find_iter(text)
            .any(|name| trimmed.contains(name.as_str().trim_matches('`')))
}
