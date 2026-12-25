use super::*;
use crate::report::{Affected, Finding};

fn hidden(package: &str) -> PackageCve {
    PackageCve {
        package: package.to_owned(),
        cve: "CVE-2026-1".to_owned(),
    }
}

#[test]
fn hidden_entries_survive_and_can_be_taken_back() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("cache/vulnix"), &dir.path().join("state"));

    assert!(store.hidden().unwrap().is_empty());

    store
        .edit_hidden(|all| all.extend([hidden("zlib"), hidden("bash")]))
        .unwrap();
    store
        .edit_hidden(|all| {
            all.remove(&hidden("bash"));
        })
        .unwrap();

    assert_eq!(store.hidden().unwrap(), BTreeSet::from([hidden("zlib")]));
}

#[test]
fn an_unreadable_list_is_never_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().to_owned(), dir.path());
    std::fs::write(&store.hidden, "{ broken").unwrap();

    store
        .edit_hidden(|all| all.extend([hidden("zlib")]))
        .unwrap_err();

    assert_eq!(std::fs::read_to_string(&store.hidden).unwrap(), "{ broken");
}

#[test]
fn the_last_report_comes_back_and_a_broken_one_counts_as_none() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("vulnix"), dir.path());

    let report = Report {
        system: "/nix/store/a-system".into(),
        scanned_at: 7,
        packages: Vec::new(),
    };

    assert_eq!(store.report(), None);
    store.save_report(&report).unwrap();
    assert_eq!(store.report(), Some(report));

    std::fs::write(&store.report, "nonsense").unwrap();
    assert_eq!(store.report(), None);
}

#[test]
fn only_entries_that_are_neither_seen_nor_hidden_are_news() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("vulnix"), dir.path());

    let report = |packages: &[&str]| Report {
        system: "/nix/store/a-system".into(),
        scanned_at: 7,
        packages: packages
            .iter()
            .map(|name| Affected {
                name: (*name).to_owned(),
                version: "1".to_owned(),
                findings: vec![Finding {
                    cve: "CVE-2026-1".to_owned(),
                    score: None,
                    description: String::new(),
                }],
            })
            .collect(),
    };

    let later = report(&["bash", "curl", "zlib"]);
    assert!(store.unseen(&later).unwrap().is_empty(), "nothing was seen");

    store.mark_seen(&report(&["bash"])).unwrap();
    store
        .edit_hidden(|all| all.extend([hidden("zlib")]))
        .unwrap();

    assert_eq!(
        store.unseen(&later).unwrap(),
        BTreeSet::from([hidden("curl")])
    );
}

#[test]
fn entries_hidden_at_the_same_time_are_all_kept() {
    const COUNT: usize = 16;

    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("vulnix"), dir.path());

    std::thread::scope(|scope| {
        for number in 0..COUNT {
            let shared = &store;

            scope.spawn(move || {
                shared
                    .edit_hidden(|all| all.extend([hidden(&number.to_string())]))
                    .unwrap();
            });
        }
    });

    assert_eq!(store.hidden().unwrap().len(), COUNT);
}

#[test]
fn the_report_of_a_home_leaves_the_one_of_the_system_alone() {
    let dir = tempfile::tempdir().unwrap();
    let system = Store::at(dir.path().join("cache/vulnix"), &dir.path().join("state"));
    let home = system.clone().for_home();

    let report = Report {
        packages: Vec::new(),
        system: PathBuf::from("/nix/store/x-home-manager-generation"),
        scanned_at: 1,
    };

    home.save_report(&report).unwrap();
    home.mark_seen(&report).unwrap();
    home.edit_hidden(|all| all.extend([hidden("zlib")]))
        .unwrap();

    assert!(system.report().is_none() && !system.seen.exists());
    assert_eq!(home.report().map(|it| it.system), Some(report.system));
    assert_eq!(system.hidden().unwrap(), BTreeSet::from([hidden("zlib")]));
    assert_eq!(home.data(), system.data());
}
