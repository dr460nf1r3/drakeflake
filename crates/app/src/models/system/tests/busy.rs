use std::sync::{Arc, mpsc};

use drakeflake_exec::testing::{ScriptedRunner, success};

use super::super::SystemModel;
use crate::hub::test_support::{console_lines, local_target, set_target};
use crate::hub::{Hub, apply};

#[test]
fn a_running_operation_keeps_its_target() {
    let dir = tempfile::tempdir().unwrap();
    let (release, wait) = mpsc::channel::<()>();
    let gate = std::sync::Mutex::new(wait);
    let (_runner, exec) = ScriptedRunner::start(move |_| {
        // An error means the test is over.
        _ = gate.lock().unwrap().recv();
        Ok(success(""))
    });

    let hub = Arc::new(Hub::with_context(exec));
    set_target(&hub, Some(local_target(dir.path())));

    let mut model = SystemModel {
        hub: Arc::clone(&hub),
        ..SystemModel::default()
    };

    apply::track_in_git(&hub);
    assert!(hub.is_busy());
    let refusal = model.retarget(
        "/etc/other".to_owned(),
        String::new(),
        String::new(),
        String::new(),
    );

    assert_ne!(refusal, "");

    assert_eq!(model.target.flake(), "");
    assert!(
        console_lines(&hub)
            .iter()
            .any(|line| line.contains("Another operation is still running"))
    );
    drop(release);
}
