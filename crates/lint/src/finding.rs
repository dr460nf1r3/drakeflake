use std::fmt;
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
    pub fix: String,
}

pub struct Located<'a> {
    pub path: &'a Path,
    pub finding: &'a Finding,
}

struct Allow {
    at: Point,
    row: usize,
    rules: Vec<String>,
    used: Vec<bool>,
}

impl Finding {
    pub const fn new(at: Point, rule: Rule, problem: String) -> Self {
        Self {
            at,
            rule,
            problem,
            fix: String::new(),
        }
    }

    pub fn fix(mut self, fix: impl Into<String>) -> Self {
        self.fix = fix.into();
        self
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
            kept.push(
                Finding::new(
                    comment.start(),
                    Rule::AllowWithoutReason,
                    "`drakeflake-lint: allow(…)` without a reason.".to_owned(),
                )
                .fix("Add the reason after the closing parenthesis, in one sentence."),
            );
        }

        let rules: Vec<String> = rules
            .split(',')
            .map(|rule| rule.trim().to_owned())
            .collect();

        allows.push(Allow {
            at: comment.start(),
            row: comment.end.row,
            used: vec![false; rules.len()],
            rules,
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
        for (rule, used) in allow.rules.iter().zip(&mut allow.used) {
            if rule == finding.rule.name() {
                *used = true;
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
        .zip(&allow.used)
        .filter_map(|(rule, used)| {
            if !known.contains(&rule.as_str()) {
                Some(
                    Finding::new(
                        allow.at,
                        Rule::AllowUnknown,
                        format!("`allow({rule})` names no rule."),
                    )
                    .fix("Use a rule name as the lint prints it."),
                )
            } else if *used {
                None
            } else {
                Some(
                    Finding::new(
                        allow.at,
                        Rule::AllowUnused,
                        format!("`allow({rule})` suppresses nothing here."),
                    )
                    .fix("Remove the rule from the directive, or the whole directive."),
                )
            }
        })
        .collect()
}
