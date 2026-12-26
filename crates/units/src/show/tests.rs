use drakeflake_exec::testing::{ScriptedRunner, success};

use super::*;

fn shown(text: &str) -> Shown {
    let (runner, exec) = ScriptedRunner::answering(vec![Ok(success(text))]);
    let found = show(&exec, Manager::System, &"a.service".parse().unwrap()).unwrap();

    let calls = runner.calls();
    let (last, options) = calls[0].args.split_last().unwrap();
    assert_eq!(
        (last.to_str(), options.last().unwrap().to_str()),
        (Some("a.service"), Some("--"))
    );

    found
}

fn allowed(unit: &Shown) -> Vec<&'static str> {
    Action::ALL
        .into_iter()
        .filter(|action| unit.allows(*action))
        .map(Action::verb)
        .collect()
}

#[test]
fn a_running_unit_can_be_stopped_and_a_failed_one_restarted() {
    let running = shown(
        "LoadState=loaded\nActiveState=active\nSubState=running\nNRestarts=2\n\
         FragmentPath=/etc/systemd/system/a.service\nCanStart=yes\nCanStop=yes\nCanReload=yes\n\
         RefuseManualStart=no\nRefuseManualStop=no\n",
    );

    assert_eq!(running.restarts, 2);
    assert_eq!(allowed(&running), ["stop", "restart", "reload"]);

    let failed = shown("ActiveState=failed\nResult=exit-code\nCanStart=yes\nCanStop=yes\n");
    assert_eq!(failed.result, "exit-code");
    assert_eq!(failed.fragment, None);
    assert_eq!(allowed(&failed), ["restart"]);
}

#[test]
fn a_unit_that_refuses_users_offers_nothing() {
    let refusing = shown(
        "ActiveState=active\nCanStart=yes\nCanStop=yes\nRefuseManualStart=yes\nRefuseManualStop=yes\n",
    );

    assert_eq!(allowed(&refusing), <[&str; 0]>::default());
}

#[test]
fn a_stopped_unit_can_only_be_started() {
    let stopped = shown("ActiveState=inactive\nCanStart=yes\nCanStop=yes\nCanReload=yes\n");

    assert_eq!(allowed(&stopped), ["start"]);
}
