use drakeflake_exec::testing::{ScriptedRunner, failure, success};
use drakeflake_units::Action;

use super::*;
use crate::hub::test_support::texts;

fn sshd(manager: Manager) -> UnitKey {
    UnitKey {
        manager,
        name: "sshd.service".parse().unwrap(),
    }
}

fn command_for(manager: Manager, polkit: &'static str) -> Vec<String> {
    let (_runner, context) = ScriptedRunner::start(move |_| Ok(success(polkit)));
    let hub = Arc::new(Hub::with_context(context));

    texts(&command(
        &Exclusive::detached(&hub),
        &sshd(manager),
        Action::Restart,
    ))
}

#[test]
fn systemd_asks_for_the_rights_itself() {
    assert_eq!(
        command_for(Manager::System, "LoadState=loaded\n"),
        ["systemctl", "restart", "--", "sshd.service"]
    );
}

#[test]
fn a_unit_of_the_user_never_gets_root() {
    assert_eq!(
        command_for(Manager::User, "LoadState=not-found\n"),
        ["systemctl", "--user", "restart", "--", "sshd.service"]
    );
}

#[test]
fn a_missing_systemd_of_the_user_hides_no_system_unit() {
    let read = |manager| match manager {
        Manager::System => Ok(vec!["a"]),
        Manager::User => {
            let (_runner, exec) = ScriptedRunner::start(|_| Ok(failure("no bus")));
            drakeflake_units::list(&exec, Manager::User, Which::All).map(|_| Vec::new())
        }
    };

    assert_eq!(
        from_each(&[Manager::System, Manager::User], read).unwrap(),
        [(Manager::System, "a")]
    );
    from_each(&[Manager::User], read).unwrap_err();
}
