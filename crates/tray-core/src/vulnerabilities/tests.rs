use drakeflake_exec::testing::{ScriptedRunner, failure, success};

use super::*;

const DAY_SECONDS: i64 = 24 * 60 * 60;

fn answer(packages: &[&str]) -> String {
    let entries: Vec<String> = packages
        .iter()
        .map(|name| {
            format!(r#"{{"pname": "{name}", "version": "1", "affected_by": ["CVE-2026-1"]}}"#)
        })
        .collect();

    format!("[{}]", entries.join(","))
}

fn names(state: &Vulnerabilities) -> Vec<&str> {
    state
        .unseen
        .iter()
        .map(|entry| entry.package.as_str())
        .collect()
}

#[test]
fn a_daily_scan_reports_only_what_the_page_did_not_show() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("vulnix"), dir.path());
    let (runner, exec) = ScriptedRunner::answering(vec![
        Ok(success(&answer(&["bash"]))),
        Ok(success(&answer(&["bash", "curl"]))),
        Ok(failure("no route")),
    ]);

    let check = |ask, now| {
        let scan = |data: &Path| {
            let vulnix = Path::new("/bin/vulnix");
            drakeflake_vulnix::scan(&exec, vulnix, "/nix/store/a-system".into(), data, now)
        };

        check_in(&store, Some(scan), ask, now).unwrap()
    };

    let first = check(Ask::WhenDue, DAY_SECONDS);
    assert!(
        first.tried && first.news.is_none(),
        "the page was never open"
    );
    store.mark_seen(&store.report().unwrap()).unwrap();

    assert!(!check(Ask::WhenDue, DAY_SECONDS + 60).tried, "not due yet");

    let second = check(Ask::WhenDue, 2 * DAY_SECONDS);
    assert_eq!(names(&second.state), ["curl"]);
    assert_eq!(
        second.news,
        Some((
            "New vulnerability".to_owned(),
            "curl (CVE-2026-1)".to_owned()
        ))
    );

    let failed = check(Ask::WhenDue, 3 * DAY_SECONDS);
    assert!(failed.tried && failed.news.is_none());
    assert_eq!(names(&failed.state), ["curl"], "the last result stays");

    store.mark_seen(&store.report().unwrap()).unwrap();
    assert_eq!(
        check(Ask::Never, 9 * DAY_SECONDS).state,
        Vulnerabilities::default()
    );
    assert_eq!(runner.calls().len(), 3);
}

#[test]
fn without_vulnix_the_line_asks_for_a_first_scan() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("vulnix"), dir.path());
    let checked = check_in(
        &store,
        None::<fn(&Path) -> Result<Report, VulnixError>>,
        Ask::WhenDue,
        0,
    )
    .unwrap();

    assert!(!checked.tried);
    assert!(checked.state.note().unwrap().contains("check once"));
}

#[test]
fn a_long_notification_is_cut() {
    let entries = ["a", "b", "c", "d", "e"].map(|name| PackageCve {
        package: name.to_owned(),
        cve: "CVE-1".to_owned(),
    });

    let (title, text) = notification(&entries.iter().collect::<Vec<_>>()).unwrap();

    assert_eq!(title, "5 new vulnerabilities");
    assert!(text.ends_with("c (CVE-1)\nand 2 more"), "{text}");
}

#[test]
fn a_report_that_cannot_be_saved_still_counts_as_a_scan() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("vulnix");
    std::fs::write(&cache, "no folder").unwrap();
    std::fs::write(dir.path().join("seen-vulnerabilities.json"), "[]").unwrap();
    let store = Store::at(cache, dir.path());
    let (_, exec) = ScriptedRunner::answering(vec![Ok(success(&answer(&["bash"])))]);

    let scan = |data: &Path| {
        let vulnix = Path::new("/bin/vulnix");
        drakeflake_vulnix::scan(&exec, vulnix, "/nix/store/a-system".into(), data, 7)
    };

    let checked = check_in(&store, Some(scan), Ask::WhenDue, 7).unwrap();

    assert!(checked.tried);
    assert_eq!(names(&checked.state), ["bash"]);
}
