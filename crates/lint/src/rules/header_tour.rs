use super::excerpt;
use crate::finding::Finding;
use crate::rule::Rule;
use crate::source::{Kind, Lang, Source, looks_like_code};
use crate::words::WHY_WORDS;

const HEADER_ROWS: usize = 30;

pub fn check(source: &Source<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();

    if source.lang != Lang::Qml {
        return findings;
    }

    for unit in source.units() {
        if !matches!(unit.kind(), Kind::Line | Kind::Block) {
            continue;
        }

        if unit.start().row > HEADER_ROWS || unit.height() < 2 {
            continue;
        }

        let text = unit.flat_text();
        if WHY_WORDS.is_match(&text) || looks_like_code(source.lang, &text) {
            continue;
        }

        findings.push(
            Finding::new(
                unit.start(),
                Rule::HeaderTour,
                format!("Comment \"{}\" tours the layout below.", excerpt(&text)),
            )
            .fix("Delete it. Keep a comment only for a non-obvious reason."),
        );
    }

    findings
}
