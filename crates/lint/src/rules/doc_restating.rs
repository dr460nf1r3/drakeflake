use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::finding::Finding;
use crate::pattern::re;
use crate::rule::Rule;
use crate::source::{Kind, Source, Unit};
use crate::words::{WHY_WORDS, identifier_words, prose_words};

const GENERIC: &[&str] = &[
    "method",
    "function",
    "class",
    "service",
    "component",
    "helper",
    "value",
    "instance",
    "object",
    "property",
    "field",
    "variable",
    "constant",
    "handler",
    "data",
    "info",
    "information",
    "list",
    "parameter",
    "argument",
    "struct",
    "enum",
    "variant",
    "type",
    "output",
    "path",
    "file",
    "directory",
    "folder",
    "absolute",
    "relative",
    "option",
    "setting",
    "priority",
    "command",
    "package",
    "input",
    "revision",
    "name",
    "condition",
    "host",
    "entry",
    "user",
    "text",
    "number",
];
const GENERIC_RETURNS: &[&str] = &[
    "result", "value", "returned", "data", "response", "output", "promise", "object", "nothing",
    "void", "true", "false", "boolean", "string", "number", "array", "list", "get",
];

static PARAM_TAG: LazyLock<Regex> =
    LazyLock::new(|| re(r"^@param\s+(?:\{[^}]*\}\s+)?\[?([\w$.]+)\S*\s*(?:-\s*)?(.*)$"));
static RETURNS_TAG: LazyLock<Regex> = LazyLock::new(|| re(r"^@returns?\s+(?:\{[^}]*\}\s+)?(.*)$"));

pub fn check(source: &Source<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();

    for unit in source
        .units()
        .iter()
        .filter(|unit| unit.kind() == Kind::Doc)
    {
        let Some(name) = source
            .documented_item(unit)
            .and_then(|item| item.child_by_field_name("name"))
            .map(|name| source.node_text(name))
        else {
            continue;
        };

        let name_words: HashSet<String> = identifier_words(name).into_iter().collect();

        if only_known_words(&description(unit), &name_words, GENERIC) {
            findings.push(
                Finding::new(
                    unit.start(),
                    Rule::DocRepeatsName,
                    format!("The doc description of `{name}` only repeats its name."),
                )
                .fix("Delete it, or say what the name cannot: preconditions, side effects, units, the rule behind it."),
            );
        }

        findings.extend(check_tags(unit, &name_words));
    }

    findings
}

fn check_tags(unit: &Unit<'_, '_>, name_words: &HashSet<String>) -> Vec<Finding> {
    let mut findings = Vec::new();

    for line in unit.lines() {
        let text = line.text.trim();

        if let Some(param) = PARAM_TAG.captures(text) {
            let name = param.get(1).map_or("", |group| group.as_str());
            let name = name.rsplit('.').next().unwrap_or(name);
            let words: HashSet<String> = identifier_words(name).into_iter().collect();
            if only_known_words(
                param.get(2).map_or("", |group| group.as_str()),
                &words,
                GENERIC,
            ) {
                findings.push(
                    Finding::new(
                        line.at,
                        Rule::ParamRepeatsName,
                        format!("`@param {name}` only repeats the parameter name."),
                    )
                    .fix("Delete the tag, or say what is not obvious: allowed values, units, where it comes from, what happens when it is empty."),
                );
            }

            continue;
        }

        if let Some(returns) = RETURNS_TAG.captures(text) {
            let what = returns.get(1).map_or("", |group| group.as_str());
            if only_known_words(what, name_words, GENERIC_RETURNS) {
                findings.push(
                    Finding::new(
                        line.at,
                        Rule::EmptyReturns,
                        format!("`@returns {what}` says nothing about the result."),
                    )
                    .fix("Delete the tag, or describe the result: its shape, ordering, units, or when it is empty."),
                );
            }
        }
    }

    findings
}

fn description(unit: &Unit<'_, '_>) -> String {
    unit.lines()
        .take_while(|line| !line.opens_section())
        .map(|line| line.text.trim())
        .collect::<Vec<_>>()
        .join(" ")
}

fn only_known_words(text: &str, known: &HashSet<String>, generic: &[&str]) -> bool {
    if text.trim().is_empty() || WHY_WORDS.is_match(text) {
        return false;
    }

    let words = prose_words(text);
    !words.is_empty()
        && words
            .iter()
            .all(|word| known.contains(word) || generic.contains(&word.as_str()))
}
