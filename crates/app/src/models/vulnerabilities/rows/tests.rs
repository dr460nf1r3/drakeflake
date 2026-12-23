use super::*;

fn package(name: &str, findings: &[(&str, Option<f64>)]) -> Affected {
    Affected {
        name: name.to_owned(),
        version: "1.0".to_owned(),
        findings: findings
            .iter()
            .map(|(cve, score)| Finding {
                cve: (*cve).to_owned(),
                score: *score,
                description: String::new(),
            })
            .collect(),
    }
}

fn packages() -> Vec<Affected> {
    vec![
        package("bash", &[("CVE-2026-1", None)]),
        package(
            "openssl",
            &[("CVE-2026-2", Some(9.8)), ("CVE-2026-3", Some(5.0))],
        ),
        package("zlib", &[("CVE-2026-2", Some(7.0))]),
    ]
}

fn hidden(package: &str, cve: &str) -> BTreeSet<PackageCve> {
    BTreeSet::from([PackageCve {
        package: package.to_owned(),
        cve: cve.to_owned(),
    }])
}

fn shown(
    hidden: &BTreeSet<PackageCve>,
    query: &str,
    only_high: bool,
    with_hidden: bool,
) -> Vec<String> {
    let answer = search(
        &packages(),
        hidden,
        &Filter {
            query,
            only_high,
            with_hidden,
        },
    );

    answer["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            format!(
                "{} {}",
                row["name"].as_str().unwrap(),
                row["findings"].as_array().unwrap().len()
            )
        })
        .collect()
}

#[test]
fn the_worst_comes_first_and_the_filter_drops_what_is_below_high() {
    let none = BTreeSet::new();

    assert_eq!(
        shown(&none, "", false, false),
        ["openssl 2", "zlib 1", "bash 1"]
    );
    assert_eq!(shown(&none, "", true, false), ["openssl 1", "zlib 1"]);
    assert_eq!(shown(&none, "cve-2026-2 z", false, false), ["zlib 1"]);
}

#[test]
fn hiding_counts_for_one_package_only() {
    let hidden = hidden("zlib", "CVE-2026-2");

    assert_eq!(shown(&hidden, "", false, false), ["openssl 2", "bash 1"]);
    assert_eq!(
        shown(&hidden, "", false, true),
        ["openssl 2", "zlib 1", "bash 1"]
    );
}

#[test]
fn a_package_sinks_when_its_worst_entry_is_hidden() {
    let hidden = hidden("openssl", "CVE-2026-2");

    assert_eq!(
        shown(&hidden, "", false, false),
        ["zlib 1", "openssl 1", "bash 1"]
    );
}
