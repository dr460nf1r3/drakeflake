use core::time::Duration;

use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::hub::test_support::local_target;

/// Its hardware is not the one of this machine.
#[test]
fn another_host_or_a_mac_has_no_facts_and_is_not_evaluated() {
    let dir = tempfile::tempdir().unwrap();

    for kind in [SystemKind::NixOs, SystemKind::Darwin, SystemKind::Home] {
        let (runner, context) = ScriptedRunner::start(|_| Ok(success("elsewhere\n")));
        let hub = Arc::new(Hub::with_context(context));

        hub.session().update(|state| {
            state.target = Some(Target {
                kind,
                ..local_target(dir.path())
            });
        });

        _ = look(&hub);

        let mut messages = Vec::new();
        while messages.len() < 2 {
            messages.extend(hub.mail.hardware.wait_take(Duration::from_secs(10)));
        }

        let [HardwareMsg::Facts(None), HardwareMsg::Compared(reply)]: [HardwareMsg; 2] = messages
            .try_into()
            .unwrap_or_else(|_| panic!("two messages for {kind:?}"))
        else {
            panic!("{kind:?} has facts of this machine");
        };

        assert_eq!(reply.into_result().unwrap(), None, "{kind:?}");
        assert!(matches!(
            hub.mail.pins.take().as_slice(),
            [PinsMsg::Hardware(None)]
        ));
        assert!(!runner.calls().iter().any(|call| call.has_arg("eval")));
    }
}
