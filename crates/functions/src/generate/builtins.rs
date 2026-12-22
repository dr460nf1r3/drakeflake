use std::collections::BTreeMap;

use anyhow::{Context as _, Result};
use drakeflake_functions::Function;
use serde::Deserialize;

const MANUAL: &str = "https://nix.dev/manual/nix/latest";

/// An entry without `args` is a constant, not a function.
#[derive(Debug, Deserialize)]
struct RawBuiltin {
    args: Option<Vec<String>>,
    #[serde(default)]
    doc: Option<String>,
    #[serde(rename = "experimental-feature", default)]
    experimental: Option<String>,
    #[serde(rename = "impure-only", default)]
    impure: bool,
}

/// Older Nix versions nest them under `builtins`. A flat dump has a `builtins` constant too, whose `doc` string sends it to `Flat`.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Dump {
    Nested {
        builtins: BTreeMap<String, RawBuiltin>,
    },
    Flat(BTreeMap<String, RawBuiltin>),
}

pub fn parse(text: &str) -> Result<Vec<Function>> {
    let (Dump::Nested { builtins: entries } | Dump::Flat(entries)) =
        serde_json::from_str(text).context("the builtins dump is not an object of builtins")?;

    Ok(entries
        .into_iter()
        .filter_map(|(name, entry)| {
            Some(Function {
                path: format!("builtins.{name}"),
                doc: manual_links(entry.doc.as_deref().unwrap_or("")),
                args: entry.args?,
                builtin: true,
                experimental: entry.experimental.filter(|feature| !feature.is_empty()),
                impure: entry.impure,
                ..Function::default()
            })
        })
        .collect())
}

fn manual_links(doc: &str) -> String {
    let mut result = String::with_capacity(doc.len());
    let mut rest = doc;

    while let Some(start) = rest.find("@docroot@") {
        let (before, link) = rest.split_at(start);
        let target = link.get("@docroot@".len()..).unwrap_or("");
        let end = target
            .find(|ch: char| ch == ')' || ch == '#' || ch.is_whitespace())
            .unwrap_or(target.len());

        let page = target.get(..end).unwrap_or("");

        result.push_str(before);
        result.push_str(MANUAL);

        match page.strip_suffix(".md") {
            Some(stem) => {
                result.push_str(stem);
                result.push_str(".html");
            }
            None => result.push_str(page),
        }

        rest = target.get(end..).unwrap_or("");
    }

    result.push_str(rest);
    result
}
