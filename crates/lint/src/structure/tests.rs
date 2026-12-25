use std::collections::BTreeSet;
use std::path::Path;

use ast_grep_config::from_multiple;
use ast_grep_language::{LanguageExt as _, SupportLang};
use serde::Deserialize;

use super::{FILES, check, load, names, rules};
use crate::collect_files;

const CASES: [&str; 2] = [
    include_str!("tests/architecture.yml"),
    include_str!("tests/code.yml"),
];

#[derive(Deserialize)]
struct Cases {
    id: String,
    valid: Vec<String>,
    invalid: Vec<String>,
}

#[derive(Deserialize)]
struct Paths {
    id: String,
    #[serde(default)]
    ignores: Vec<String>,
}

fn cases() -> Vec<Cases> {
    CASES
        .into_iter()
        .flat_map(|text| from_multiple(text).unwrap())
        .collect()
}

#[test]
fn every_rule_tells_wrong_code_from_right_code() {
    for Cases { id, valid, invalid } in cases() {
        let rule = rules().unwrap().collection.get_rule(&id).unwrap();

        let is_reported = |text: &str| {
            let tree = SupportLang::Rust.ast_grep(text);
            tree.root().find(&rule.matcher).is_some()
        };

        for text in valid {
            assert!(!is_reported(&text), "{id}: {text}");
        }

        for text in invalid {
            assert!(is_reported(&text), "{id}: {text}");
        }
    }
}

#[test]
fn every_rule_has_cases() {
    let tested: Vec<String> = cases().into_iter().map(|case| case.id).collect();
    assert_eq!(tested, names().unwrap().collect::<Vec<_>>());
}

#[test]
fn a_broken_rule_is_named_with_its_file() {
    let rule = "id: a\nlanguage: rust\nmessage: Do b.\nnote: c\nrule: { kind: block }";

    for (text, problem) in [
        (
            "id: a\nlanguage: rust\nrule: { kind: nothing }",
            "cannot read x.yml",
        ),
        (
            "id: a\nlanguage: rust\nmesage: Do b.\nrule: { kind: block }",
            "cannot read x.yml",
        ),
        (
            "language: rust\nrule: { kind: block }",
            "x.yml has a rule without an id",
        ),
        (
            "id: a\nlanguage: rust\nrule: { kind: block }",
            "x.yml: a needs a message and a note",
        ),
        (&format!("{rule}\n---\n{rule}"), "x.yml: a exists already"),
        (
            &rule.replace("id: a", "id: comment-style"),
            "x.yml: comment-style exists already",
        ),
    ] {
        let error = load(&[("x.yml", text)]).err().unwrap();
        assert_eq!(error.to_string(), problem, "{text}");
    }
}

#[test]
fn every_rule_covers_a_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

    let covered: BTreeSet<&str> = collect_files(&root.join("crates"))
        .unwrap()
        .iter()
        .flat_map(|(path, _)| {
            let path = path.strip_prefix(&root).unwrap();
            rules().unwrap().collection.for_path(path)
        })
        .map(|rule| rule.id.as_str())
        .collect();

    assert_eq!(covered, names().unwrap().collect());
}

#[test]
fn every_file_that_a_rule_leaves_out_exists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

    for Paths { id, ignores } in FILES
        .into_iter()
        .flat_map(|(_, text)| from_multiple::<Paths>(text).unwrap())
    {
        for path in ignores {
            assert!(
                path.contains('*') || root.join(&path).exists(),
                "{id}: {path}"
            );
        }
    }
}

#[test]
fn a_rule_covers_only_its_files() {
    let code = "fn run() { Command::new(\"nix\").output(); }";

    for (path, count) in [
        ("crates/flake/src/lib.rs", 1),
        ("crates/exec/src/lib.rs", 0),
        ("crates/flake/src/lib/tests.rs", 0),
    ] {
        assert_eq!(check(Path::new(path), code).unwrap().len(), count, "{path}");
    }
}
