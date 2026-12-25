use drakeflake_vulnix::{Affected, Finding};

use super::super::*;
use crate::models::recorded;

#[test]
fn the_model_is_recorded() {
    let mut model = VulnerabilityModel::default();

    model.handle(VulnerabilitiesMsg::Shown {
        report: Some(Report {
            system: "/nix/store/x-nixos-system-alpha".into(),
            scanned_at: 1_797_000_000,
            packages: vec![Affected {
                name: "openssl".to_owned(),
                version: "3.0".to_owned(),
                findings: vec![Finding {
                    cve: "CVE-2026-2".to_owned(),
                    score: Some(9.8_f64),
                    description: "A flaw".to_owned(),
                }],
            }],
        }),
        system: None,
    });

    recorded::check(
        "vulnerabilities",
        &[("search", model.search(String::new(), false, true))],
    );
}
