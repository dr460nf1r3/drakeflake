use core::time::Duration;

use drakeflake_exec::testing::{ScriptedRunner, failure};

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
