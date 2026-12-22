use core::fmt;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use tree_sitter::Point;

use crate::pattern::re;
use crate::rule::Rule;
use crate::source::Source;

static ALLOW: LazyLock<Regex> =
    LazyLock::new(|| re(r"^\s*drakeflake-lint:\s*allow\(([a-z\-,\s]+)\)\s*(.*)$"));

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub at: Point,
    pub rule: Rule,
    pub problem: String,
    pub fix: &'static str,
}

pub struct Located<'a> {
    pub path: &'a Path,
    pub finding: &'a Finding,
}

struct Allow {
    at: Point,
    row: usize,
    rules: Vec<AllowedRule>,
}

struct AllowedRule {
    name: String,
    used: bool,
}

impl Finding {
    pub const fn new(at: Point, rule: Rule, problem: String, fix: &'static str) -> Self {
        Self {
            at,
            rule,
            problem,
            fix,
        }
    }
}

impl fmt::Display for Located<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Finding {
            at,
            rule,
            problem,
            fix,
        } = self.finding;

        writeln!(
            f,
            "{}:{}:{}: {}: {problem}",
            self.path.display(),
            at.row + 1,
            at.column + 1,
            rule.name()
        )?;
        writeln!(f, "    Why: {}", rule.why())?;
        write!(f, "    How to fix: {fix}")
    }
}

pub fn apply_allows(source: &Source<'_>, findings: Vec<Finding>, known: &[&str]) -> Vec<Finding> {
    let mut allows = Vec::new();
    let mut kept = Vec::new();

    for comment in source.comments.iter().filter(|comment| comment.directive) {
        let text = comment.text();
        let Some(captures) = ALLOW.captures(&text) else {
            continue;
        };

        let rules = captures.get(1).map_or("", |group| group.as_str());
        let reason = captures.get(2).map_or("", |group| group.as_str()).trim();

        if reason.is_empty() {
            kept.push(Finding::new(
                comment.start(),
                Rule::AllowWithoutReason,
                "`drakeflake-lint: allow(…)` without a reason.".to_owned(),
                "Add the reason after the closing parenthesis, in one sentence.",
            ));
        }

        allows.push(Allow {
            at: comment.start(),
            row: comment.end.row,
            rules: rules
                .split(',')
                .map(|rule| AllowedRule {
                    name: rule.trim().to_owned(),
                    used: false,
                })
                .collect(),
        });
    }

    kept.extend(
        findings
            .into_iter()
            .filter(|finding| !suppress(&mut allows, finding)),
    );
    kept.extend(allows.iter().flat_map(|allow| stale(allow, known)));
    kept.sort_by_key(|finding| (finding.at.row, finding.at.column));
    kept
}

fn suppress(allows: &mut [Allow], finding: &Finding) -> bool {
    let mut suppressed = false;

    for allow in allows
        .iter_mut()
        .filter(|allow| allow.row == finding.at.row || allow.row + 1 == finding.at.row)
    {
        for rule in &mut allow.rules {
            if rule.name == finding.rule.name() {
                rule.used = true;
                suppressed = true;
            }
        }
    }

    suppressed
}

fn stale(allow: &Allow, known: &[&str]) -> Vec<Finding> {
    allow
        .rules
        .iter()
        .filter_map(|AllowedRule { name, used }| {
            if !known.contains(&name.as_str()) {
                Some(Finding::new(
                    allow.at,
                    Rule::AllowUnknown,
                    format!("`allow({name})` names no rule."),
                    "Use a rule name as the lint prints it.",
                ))
            } else if *used {
                None
            } else {
                Some(Finding::new(
                    allow.at,
                    Rule::AllowUnused,
                    format!("`allow({name})` suppresses nothing here."),
                    "Remove the rule from the directive, or the whole directive.",
                ))
            }
        })
        .collect()
}
