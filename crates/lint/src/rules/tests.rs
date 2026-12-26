mod artifacts;
mod bare_component;
mod blank_before;
mod comment_lines;
mod comment_style;
mod commented_code;
mod doc_restating;
mod draft_internals;
mod filler;
mod function_types;
mod header_tour;
mod known_term;
mod missing_function;
mod restating;
mod semicolon;
mod separate;
mod suppression;
mod ui_text;
mod untranslated;
mod variant_label;

use std::path::Path;

use super::lint_file;
use crate::finding::Finding;
use crate::source::Lang;

fn lint_text(lang: Lang, text: &str) -> Vec<Finding> {
    lint_file(Path::new(""), lang, text).unwrap()
}

fn rules(lang: Lang, text: &str) -> Vec<&'static str> {
    lint_text(lang, text)
        .into_iter()
        .map(|finding| finding.rule.name())
        .collect()
}

fn count(lang: Lang, rule: &str, text: &str) -> usize {
    rules(lang, text)
        .into_iter()
        .filter(|found| *found == rule)
        .count()
}
