use crate::finding::Finding;
use crate::rule::Rule;
use crate::source::{Lang, Source};

/// Tried in the engine of Qt 6.12.
const STATIC: &[&str] = &[
    "Object.fromEntries",
    "Object.groupBy",
    "Object.hasOwn",
    "Promise.allSettled",
    "Promise.any",
    "queueMicrotask",
    "structuredClone",
];

const METHODS: &[&str] = &[
    "at",
    "findLast",
    "findLastIndex",
    "flat",
    "flatMap",
    "matchAll",
    "replaceAll",
    "toReversed",
    "toSorted",
    "toSpliced",
    "trimEnd",
    "trimStart",
];

pub fn check(source: &Source<'_>) -> Vec<Finding> {
    if source.lang == Lang::Rust {
        return Vec::new();
    }

    source
        .nodes_of_kind("call_expression")
        .into_iter()
        .filter_map(|call| {
            let callee = call.child_by_field_name("function")?;
            let name = source.node_text(callee);

            let method = callee
                .child_by_field_name("property")
                .map(|property| source.node_text(property));

            let is_missing =
                STATIC.contains(&name) || method.is_some_and(|method| METHODS.contains(&method));

            is_missing.then(|| {
                Finding::new(
                    callee.start_position(),
                    Rule::MissingFunction,
                    format!("The QML engine has no `{}`.", method.unwrap_or(name)),
                    "Use what the engine has, for example `reduce` with `Object.assign`, or `split` and `join`.",
                )
            })
        })
        .collect()
}
