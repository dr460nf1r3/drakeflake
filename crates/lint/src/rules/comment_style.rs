use crate::finding::Finding;
use crate::rule::Rule;
use crate::source::{Kind, Lang, Source};

pub fn check(source: &Source<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();

    for comment in source
        .comments
        .iter()
        .filter(|comment| !comment.slashes && !comment.directive)
    {
        let fix = match (source.lang, comment.kind) {
            (_, Kind::Block) => "Write it as `//` lines.",
            (Lang::Rust, Kind::Doc) => "Write it as `///` lines.",
            (Lang::Rust, Kind::InnerDoc) => "Write it as `//!` lines.",
            (Lang::Rust | Lang::Qml | Lang::Js, Kind::Line)
            | (Lang::Qml | Lang::Js, Kind::Doc | Kind::InnerDoc) => continue,
        };

        findings.push(Finding::new(
            comment.start(),
            Rule::CommentStyle,
            "Block comment.".to_owned(),
            fix,
        ));
    }

    findings
}
