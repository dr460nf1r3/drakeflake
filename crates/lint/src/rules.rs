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
#[cfg(test)]
mod tests;
mod ui_text;
mod untranslated;
mod variant_label;

use std::path::Path;

use anyhow::Result;

use crate::finding::{Finding, apply_allows};
use crate::rule::Rule;
use crate::source::{Lang, Source, flatten, parse};
use crate::structure;

const EXCERPT_CHARS: usize = 50;

/// Findings on one spot keep this order, since sorting by position is stable.
const CHECKS: [Check; 19] = [
    artifacts::check,
    bare_component::check,
    blank_before::check,
    comment_lines::check,
    comment_style::check,
    commented_code::check,
    doc_restating::check,
    draft_internals::check,
    filler::check,
    function_types::check,
    header_tour::check,
    known_term::check,
    missing_function::check,
    restating::check,
    semicolon::check,
    separate::check,
    ui_text::check,
    untranslated::check,
    variant_label::check,
];

type Check = fn(&Source<'_>) -> Vec<Finding>;

pub fn lint_file(path: &Path, lang: Lang, text: &str) -> Result<Vec<Finding>> {
    let mut findings = if lang == Lang::Rust {
        structure::check(path, text)?
    } else {
        Vec::new()
    };

    let known: Vec<&str> = Rule::CHECKED
        .into_iter()
        .chain(structure::names()?)
        .collect();

    let prepared = lang.prepare(text);
    let tree = parse(lang, &prepared)?;

    let source = Source::new(lang, &prepared, &tree);
    findings.extend(CHECKS.iter().flat_map(|check| check(&source)));

    Ok(apply_allows(&source, findings, &known))
}

pub fn excerpt(text: &str) -> String {
    let flat = flatten(text);
    if flat.chars().count() <= EXCERPT_CHARS {
        return flat;
    }

    let short: String = flat.chars().take(EXCERPT_CHARS - "...".len()).collect();
    format!("{short}...")
}
