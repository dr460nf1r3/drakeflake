use super::excerpt;
use crate::finding::Finding;
use crate::glossary;
use crate::rule::Rule;
use crate::source::{Lang, Source};

/// `term: "…"` as a binding of a page or as a field of a script.
pub fn check(source: &Source<'_>) -> Vec<Finding> {
    if source.lang == Lang::Rust {
        return Vec::new();
    }

    ["ui_binding", "pair"]
        .into_iter()
        .flat_map(|kind| source.nodes_of_kind(kind))
        .filter(|field| {
            field
                .named_child(0)
                .is_some_and(|name| source.node_text(name) == "term")
        })
        .filter_map(|field| {
            let value = field.named_child(1)?;
            let text = source.node_text(value).trim_end_matches(';');
            let term = text.strip_prefix('"')?.strip_suffix('"')?;

            (!glossary::has(term)).then(|| {
                Finding::new(
                    value.start_position(),
                    Rule::KnownTerm,
                    format!("The glossary has no term `{}`.", excerpt(term)),
                    "Add a `case` to `src/qml/main/glossary.js`, or use one of its terms.",
                )
            })
        })
        .collect()
}
