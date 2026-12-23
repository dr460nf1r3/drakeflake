use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::store::PackageCve;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// The store path of the scanned system.
    pub system: PathBuf,
    /// Seconds since the epoch.
    pub scanned_at: i64,
    pub packages: Vec<Affected>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Affected {
    pub name: String,
    pub version: String,
    /// The highest score first.
    pub findings: Vec<Finding>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    pub cve: String,
    /// The CVSS 3 base score. New entries often have none.
    pub score: Option<f64>,
    pub description: String,
}

#[derive(Deserialize)]
struct Entry {
    pname: String,
    version: String,
    affected_by: Vec<String>,
    #[serde(default)]
    cvssv3_basescore: BTreeMap<String, f64>,
    #[serde(default)]
    description: BTreeMap<String, String>,
}

impl Report {
    pub(crate) fn entries(&self) -> BTreeSet<PackageCve> {
        self.packages
            .iter()
            .flat_map(|package| {
                package.findings.iter().map(|finding| PackageCve {
                    package: package.name.clone(),
                    cve: finding.cve.clone(),
                })
            })
            .collect()
    }
}

impl Finding {
    /// The score for sorting. One without a score comes last.
    #[must_use = "only reads the score"]
    pub fn rank(&self) -> f64 {
        self.score.unwrap_or_default()
    }
}

/// Reads the answer of `vulnix --json`. It lists a version twice when two builds of it have different patches.
pub fn parse(answer: &str) -> Result<Vec<Affected>, serde_json::Error> {
    let entries: Vec<Entry> = serde_json::from_str(answer)?;
    let mut packages: BTreeMap<(String, String), BTreeMap<String, Finding>> = BTreeMap::new();

    for mut entry in entries {
        let findings = packages.entry((entry.pname, entry.version)).or_default();

        for cve in entry.affected_by {
            let finding = Finding {
                score: entry.cvssv3_basescore.get(&cve).copied(),
                description: entry.description.remove(&cve).unwrap_or_default(),
                cve: cve.clone(),
            };

            findings.insert(cve, finding);
        }
    }

    Ok(packages
        .into_iter()
        .map(|((name, version), findings)| {
            let mut findings: Vec<Finding> = findings.into_values().rev().collect();
            findings.sort_by(|one, other| other.rank().total_cmp(&one.rank()));

            Affected {
                name,
                version,
                findings,
            }
        })
        .collect())
}

#[cfg(test)]
mod tests;
