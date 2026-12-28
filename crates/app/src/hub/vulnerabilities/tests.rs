use core::time::Duration;

use drakeflake_exec::testing::{ScriptedRunner, failure};
use drakeflake_vulnix::{Affected, Finding};

use super::*;
use crate::hub::Unanswered;

/// A save reads the flake again, and a scan can take minutes.
#[test]
fn a_reload_does_not_end_a_scan() {
    let (asked, asks) = std::sync::mpsc::channel();
    let (go_on, wait) = std::sync::mpsc::channel::<()>();
    let wait = std::sync::Mutex::new(wait);

    let (_runner, context) = ScriptedRunner::start(move |call| {
        asked.send(()).unwrap();
        _ = wait.lock().unwrap().recv();
        assert!(!call.is_cancelled(), "the reload cancelled the scan");
        Ok(failure("error: no vulnix"))
    });

    let hub = Arc::new(Hub::with_context(context));
    _ = scan(&hub);
    _ = asks.recv_timeout(Duration::from_secs(5));
    hub.session().begin_load(None, |_| true);
    drop(go_on);

    let mut messages = hub.mail.vulnerabilities.wait_take(Duration::from_secs(10));
    let Some(VulnerabilitiesMsg::Scanned(reply)) = messages.pop() else {
        panic!("the scan has an end");
    };

    assert!(!matches!(reply.into_result(), Err(Unanswered::Stopped)));
}

#[test]
fn only_the_page_takes_new_findings_from_the_tray() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().join("cache"), dir.path());
    let empty = Report {
        system: "/nix/store/x-system".into(),
        scanned_at: 7,
        packages: Vec::new(),
    };

    store.mark_seen(&empty).unwrap();

    let report = Report {
        packages: vec![Affected {
            name: "openssl".to_owned(),
            version: "3.0".to_owned(),
            findings: vec![Finding {
                cve: "CVE-2026-0001".to_owned(),
                score: Some(9.8_f64),
                description: String::new(),
            }],
        }],
        ..empty
    };

    store.save_report(&report).unwrap();

    assert_eq!(
        last_report(&store, ShownOn::Overview).as_ref(),
        Some(&report)
    );
    assert_eq!(store.unseen(&report).unwrap().len(), 1);

    assert_eq!(last_report(&store, ShownOn::Page).as_ref(), Some(&report));
    assert!(store.unseen(&report).unwrap().is_empty());
}
