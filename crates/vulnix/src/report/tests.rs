use super::*;

/// Recorded from vulnix 1.12.5, shortened.
const ANSWER: &str = r#"[
 {
  "name": "openssl-3.5.9",
  "pname": "openssl",
  "version": "3.5.9",
  "derivation": "/nix/store/a-openssl-3.5.9.drv",
  "affected_by": ["CVE-2025-1000", "CVE-2026-1000", "CVE-2026-1001"],
  "whitelisted": [],
  "cvssv3_basescore": {"CVE-2026-1000": 5.5, "CVE-2026-1001": 9.8},
  "description": {"CVE-2026-1000": "Made up."}
 },
 {
  "name": "openssl-3.6.5",
  "pname": "openssl",
  "version": "3.6.5",
  "derivation": "/nix/store/b-openssl-3.6.5.drv",
  "affected_by": ["CVE-2026-1000"],
  "whitelisted": [],
  "cvssv3_basescore": {},
  "description": {}
 },
 {
  "name": "openssl-3.5.9",
  "pname": "openssl",
  "version": "3.5.9",
  "derivation": "/nix/store/c-openssl-3.5.9.drv",
  "affected_by": ["CVE-2024-7"],
  "whitelisted": [],
  "cvssv3_basescore": {"CVE-2024-7": 7.0},
  "description": {}
 }
]"#;

#[test]
fn builds_of_one_version_are_one_package_with_the_worst_first() {
    let packages = parse(ANSWER).unwrap();

    let summary: Vec<(&str, Vec<&str>)> = packages
        .iter()
        .map(|package| {
            (
                package.version.as_str(),
                package.findings.iter().map(|it| it.cve.as_str()).collect(),
            )
        })
        .collect();

    assert_eq!(
        summary,
        [
            (
                "3.5.9",
                vec![
                    "CVE-2026-1001",
                    "CVE-2024-7",
                    "CVE-2026-1000",
                    "CVE-2025-1000"
                ]
            ),
            ("3.6.5", vec!["CVE-2026-1000"]),
        ]
    );

    assert_eq!(packages[0].findings[2].description, "Made up.");
    assert_eq!(packages[0].findings[3].score, None);
}
