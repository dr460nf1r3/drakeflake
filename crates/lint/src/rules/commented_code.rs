use crate::finding::Finding;
use crate::rule::Rule;
use crate::source::{Source, looks_like_code};

pub fn check(source: &Source<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();

    for unit in source.units() {
        let prose = unit.kind().is_plain();
        if prose && looks_like_code(source.lang, &unit.text()) {
            findings.push(Finding::new(
                unit.start(),
                Rule::CommentedCode,
                "Commented-out code.".to_owned(),
                "Delete it. If it documents a deliberate alternative, replace it with a one-line comment that says why.",
            ));
        }
    }

    findings
}
