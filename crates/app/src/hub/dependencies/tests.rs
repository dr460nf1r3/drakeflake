use core::time::Duration;

use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;
use crate::hub::test_support::{local_target, set_target};

#[test]
fn nix_is_asked_in_the_folder_of_the_flake() {
    let flake = tempfile::tempdir().unwrap();
    let (runner, context) =
        ScriptedRunner::answering(vec![Ok(success("/s/a-app\n└───bin/app: …b-lib…\n"))]);

    let hub = Arc::new(Hub::with_context(context));
    set_target(&hub, Some(local_target(flake.path())));

    let _ticket = find_evidence(&hub, "/s/a-app".to_owned(), "/s/b-lib".to_owned());
    let mut messages = hub.mail.dependencies.wait_take(Duration::from_secs(10));

    let Some(DependenciesMsg::Evidence(reply)) = messages.pop() else {
        panic!("no answer: {messages:?}");
    };

    assert_eq!(reply.into_result().unwrap(), "└───bin/app: …b-lib…");
    assert_eq!(runner.calls()[0].cwd.as_deref(), Some(flake.path()));
}
