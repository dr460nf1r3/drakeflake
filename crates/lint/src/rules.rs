mod artifacts;
mod blank_before;
mod comment_lines;
mod comment_style;
mod commented_code;
mod doc_restating;
mod filler;
mod function_types;
mod header_tour;
mod restating;
mod semicolon;
mod separate;
#[cfg(test)]
mod tests;
mod untranslated;
mod variant_label;

use crate::finding::{Finding, apply_allows};
use crate::rule::Rule;
use crate::source::{Lang, ParseError, Source, flatten, parse};

const EXCERPT_CHARS: usize = 50;

/// Findings on one spot keep this order, since sorting by position is stable.
const CHECKS: [Check; 14] = [
    artifacts::check,
    blank_before::check,
    comment_lines::check,
    comment_style::check,
    commented_code::check,
    doc_restating::check,
    filler::check,
    function_types::check,
    header_tour::check,
    restating::check,
    semicolon::check,
    separate::check,
    untranslated::check,
    variant_label::check,
];

type Check = fn(&Source<'_>) -> Vec<Finding>;

pub fn lint_text(lang: Lang, text: &str) -> Result<Vec<Finding>, ParseError> {
    let prepared = lang.prepare(text);
    let tree = parse(lang, &prepared)?;

    let source = Source::new(lang, &prepared, &tree);
    let findings = CHECKS.iter().flat_map(|check| check(&source)).collect();

    Ok(apply_allows(&source, findings, &Rule::CHECKED))
}

fn excerpt(text: &str) -> String {
    let flat = flatten(text);
    if flat.chars().count() <= EXCERPT_CHARS {
        return flat;
    }

    let short: String = flat.chars().take(EXCERPT_CHARS - "...".len()).collect();
    format!("{short}...")
}
