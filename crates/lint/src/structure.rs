//! The rules in `rules/*.yml`, which match the structure of Rust code with ast-grep.

#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::LazyLock;

use anyhow::{Context as _, Result, anyhow, ensure};
use ast_grep_config::{GlobalRules, RuleCollection, from_yaml_string};
use ast_grep_core::AstGrep;
use ast_grep_language::SupportLang;
use tree_sitter::Point;

use crate::finding::Finding;
use crate::rule::Rule;
use crate::rules::excerpt;

const FILES: [(&str, &str); 2] = [
    (
        "architecture.yml",
        include_str!("../rules/architecture.yml"),
    ),
    ("code.yml", include_str!("../rules/code.yml")),
];

static RULES: LazyLock<Result<Rules>> = LazyLock::new(|| load(&FILES));

struct Rules {
    collection: RuleCollection<SupportLang>,
    names: Vec<String>,
}

fn load(files: &[(&str, &str)]) -> Result<Rules> {
    let mut rules = Vec::new();
    let mut names = Vec::new();

    for (file, text) in files {
        let read = from_yaml_string::<SupportLang>(text, &GlobalRules::default())
            .with_context(|| format!("cannot read {file}"))?;

        for rule in read {
            let name = rule.id.clone();
            let has_reason = rule.note.as_ref().is_some_and(|note| !note.is_empty());

            ensure!(!name.is_empty(), "{file} has a rule without an id");
            ensure!(
                has_reason && !rule.message.is_empty(),
                "{file}: {name} needs a message and a note"
            );
            ensure!(
                !names.contains(&name) && !Rule::CHECKED.contains(&name.as_str()),
                "{file}: {name} exists already"
            );

            names.push(name);
            rules.push(rule);
        }
    }

    Ok(Rules {
        collection: RuleCollection::try_new(rules).context("cannot read the paths of the rules")?,
        names,
    })
}

/// Checked once up front, so a broken rule is not reported as a problem of the first file.
pub fn check_rules() -> Result<()> {
    rules().map(drop)
}

fn rules() -> Result<&'static Rules> {
    RULES.as_ref().map_err(|error| anyhow!("{error:#}"))
}

/// The names that an `allow` directive can use.
pub fn names() -> Result<impl Iterator<Item = &'static str>> {
    Ok(rules()?.names.iter().map(String::as_str))
}

/// `path` is relative to the repository, as the paths in the rules are.
pub fn check(path: &Path, text: &str) -> Result<Vec<Finding>> {
    let tree = AstGrep::try_new(text, SupportLang::Rust)
        .map_err(|error| anyhow!("the Rust parser gave no syntax tree: {error}"))?;

    let mut findings = Vec::new();

    for rule in rules()?.collection.for_path(path) {
        for found in tree.root().find_all(&rule.matcher) {
            let (row, column) = found.start_pos().byte_point();

            findings.push(Finding::new(
                Point { row, column },
                Rule::Structure {
                    name: &rule.id,
                    why: rule.note.as_deref().unwrap_or_default(),
                },
                format!("`{}`", excerpt(&found.text())),
                &rule.message,
            ));
        }
    }

    Ok(findings)
}
