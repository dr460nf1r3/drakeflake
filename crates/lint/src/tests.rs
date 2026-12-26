use std::path::Path;

use tree_sitter::Point;

use crate::finding::{Finding, Located};
use crate::rule::Rule;
use crate::source::Lang;

#[test]
fn only_rust_qml_and_javascript_files_are_linted() {
    for (path, lang) in [
        ("crates/app/src/main.rs", Some(Lang::Rust)),
        ("src/qml/Main.qml", Some(Lang::Qml)),
        ("src/qml/main/helpers.js", Some(Lang::Js)),
        ("README.md", None),
        ("src/qml/qmldir", None),
        ("flake.nix", None),
    ] {
        assert_eq!(Lang::of(Path::new(path)), lang, "{path}");
    }
}

#[test]
fn findings_print_one_based_positions_with_why_and_fix() {
    let finding = Finding::new(
        Point { row: 0, column: 4 },
        Rule::Semicolon,
        "A semicolon in a comment.".to_owned(),
        "End the sentence.",
    );

    let located = Located {
        path: Path::new("crates/x/src/lib.rs"),
        finding: &finding,
    };

    assert_eq!(
        located.to_string(),
        "crates/x/src/lib.rs:1:5: no-comment-semicolon: A semicolon in a comment.\n    Why: Clauses chained with `;` read like generated text and usually pack two thoughts into one line.\n    How to fix: End the sentence."
    );
}

/// No wildcard arm, so a new rule cannot skip the question.
const fn suppressible(rule: Rule) -> bool {
    match rule {
        // `structure::names` lists these.
        Rule::Structure { name: _, why: _ }
        | Rule::AllowWithoutReason
        | Rule::AllowUnknown
        | Rule::AllowUnused => false,
        Rule::Placeholder
        | Rule::Stub
        | Rule::BareComponent
        | Rule::MissingFunction
        | Rule::BlankBeforeComment
        | Rule::LongDoc
        | Rule::LongBodyComment
        | Rule::LongComment
        | Rule::CommentStyle
        | Rule::CommentedCode
        | Rule::DocRepeatsName
        | Rule::ParamRepeatsName
        | Rule::EmptyReturns
        | Rule::Divider
        | Rule::DraftInternals
        | Rule::Filler
        | Rule::FunctionTypes
        | Rule::HeaderTour
        | Rule::KnownTerm
        | Rule::Restating
        | Rule::Semicolon
        | Rule::SeparateStatements
        | Rule::UiText
        | Rule::Untranslated
        | Rule::VariantLabel => true,
    }
}

#[test]
fn every_reported_rule_can_be_allowed_by_name() {
    let all = [
        Rule::AllowWithoutReason,
        Rule::AllowUnknown,
        Rule::AllowUnused,
        Rule::Placeholder,
        Rule::Stub,
        Rule::BlankBeforeComment,
        Rule::LongDoc,
        Rule::LongBodyComment,
        Rule::LongComment,
        Rule::CommentStyle,
        Rule::CommentedCode,
        Rule::DocRepeatsName,
        Rule::ParamRepeatsName,
        Rule::EmptyReturns,
        Rule::Divider,
        Rule::BareComponent,
        Rule::DraftInternals,
        Rule::MissingFunction,
        Rule::Filler,
        Rule::FunctionTypes,
        Rule::HeaderTour,
        Rule::KnownTerm,
        Rule::Restating,
        Rule::Semicolon,
        Rule::SeparateStatements,
        Rule::Untranslated,
        Rule::VariantLabel,
    ];

    for rule in all {
        assert_eq!(
            Rule::CHECKED.contains(&rule.name()),
            suppressible(rule),
            "{rule:?}"
        );
    }

    for name in Rule::CHECKED {
        assert_eq!(
            Rule::CHECKED.iter().filter(|other| **other == name).count(),
            1,
            "{name}"
        );
    }
}
