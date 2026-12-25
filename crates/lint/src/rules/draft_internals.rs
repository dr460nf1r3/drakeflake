use crate::finding::Finding;
use crate::rule::Rule;
use crate::source::{Lang, Source};

const INTERNALS: [&str; 2] = ["byKey", "byTarget"];

pub fn check(source: &Source<'_>) -> Vec<Finding> {
    if source.lang == Lang::Rust {
        return Vec::new();
    }

    source
        .nodes_of_kind("member_expression")
        .into_iter()
        .filter_map(|member| {
            let property = member.child_by_field_name("property")?;
            let owner = member
                .child_by_field_name("object")?
                .child_by_field_name("property")?;

            let name = source.node_text(property);
            let is_internal = INTERNALS.contains(&name) && source.node_text(owner) == "drafts";

            is_internal.then(|| {
                Finding::new(
                    property.start_position(),
                    Rule::DraftInternals,
                    format!("`{name}` is how `main/Drafts.qml` keeps the drafts."),
                    "Ask `app.drafts` by option, with `of` or `below`.",
                )
            })
        })
        .collect()
}
