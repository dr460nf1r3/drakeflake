use super::*;

#[test]
fn the_unit_comes_last_after_the_end_of_the_options() {
    let unit = "sshd.service".parse().unwrap();

    assert_eq!(
        action_args(Manager::System, Action::Restart, &unit),
        ["restart", "--", "sshd.service"]
    );
    assert_eq!(
        action_args(Manager::User, Action::Stop, &unit),
        ["--user", "stop", "--", "sshd.service"]
    );
}

#[test]
fn only_the_four_actions_are_known() {
    for action in Action::ALL {
        assert_eq!(action.verb().parse(), Ok(action));
    }

    assert_eq!("disable".parse::<Action>().ok(), None);
    assert_eq!("--force".parse::<Action>().ok(), None);
}
