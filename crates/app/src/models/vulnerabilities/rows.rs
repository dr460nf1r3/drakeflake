use std::collections::BTreeSet;

use drakeflake_vulnix::{Affected, Finding, PackageCve};
use serde_json::{Value, json};

/// Where CVSS 3 calls a score high.
const HIGH: f64 = 7.0;

pub struct Filter<'a> {
    /// In lower case. Each word must be in the name of the package or in one CVE number.
    pub query: &'a str,
    pub only_high: bool,
    pub with_hidden: bool,
}

pub fn search(packages: &[Affected], hidden: &BTreeSet<PackageCve>, filter: &Filter<'_>) -> Value {
    let is_hidden = |package: &Affected, finding: &Finding| {
        hidden.contains(&PackageCve {
            package: package.name.clone(),
            cve: finding.cve.clone(),
        })
    };

    let mut found: Vec<(&Affected, Vec<(&Finding, bool)>)> = packages
        .iter()
        .filter(|package| matches(package, filter.query))
        .map(|package| {
            let findings = package
                .findings
                .iter()
                .filter(|finding| !filter.only_high || finding.rank() >= HIGH)
                .map(|finding| (finding, is_hidden(package, finding)))
                .filter(|(_, is_hidden)| filter.with_hidden || !is_hidden)
                .collect();

            (package, findings)
        })
        .filter(|(_, findings): &(_, Vec<_>)| !findings.is_empty())
        .collect();

    found.sort_by(|(_, one), (_, other)| {
        worst(other)
            .total_cmp(&worst(one))
            .then_with(|| other.len().cmp(&one.len()))
    });

    json!({
        "hidden": packages
            .iter()
            .flat_map(|package| package.findings.iter().filter(|finding| is_hidden(package, finding)))
            .count(),
        "findings": found.iter().map(|(_, findings)| findings.len()).sum::<usize>(),
        "rows": found.iter().map(|(package, findings)| row(package, findings)).collect::<Vec<_>>(),
    })
}

fn matches(package: &Affected, query: &str) -> bool {
    let name = package.name.to_lowercase();

    query.split_whitespace().all(|word| {
        name.contains(word)
            || package
                .findings
                .iter()
                .any(|finding| finding.cve.to_lowercase().contains(word))
    })
}

fn worst(findings: &[(&Finding, bool)]) -> f64 {
    findings.first().map_or(0.0, |(finding, _)| finding.rank())
}

fn row(package: &Affected, findings: &[(&Finding, bool)]) -> Value {
    json!({
        "key": format!("{} {}", package.name, package.version),
        "name": package.name,
        "version": package.version,
        "worst": worst(findings),
        "findings": findings
            .iter()
            .map(|(finding, hidden)| json!({
                "cve": finding.cve,
                "score": finding.rank(),
                "description": finding.description,
                "hidden": hidden,
            }))
            .collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests;
