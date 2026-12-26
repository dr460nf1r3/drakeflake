use super::*;

fn definition(kind: &str, name: &str, user: bool) -> Definition {
    Definition {
        tree: OptionSource::System,
        found: UnitDefinition {
            kind: kind.to_owned(),
            name: name.to_owned(),
            user,
            file: format!("/nix/store/x-source/{name}.nix"),
            own: false,
        },
    }
}

fn unit(name: &str) -> UnitKey {
    UnitKey {
        manager: Manager::System,
        name: name.parse().unwrap(),
    }
}

fn options(all: &Definitions, unit: &UnitKey) -> Vec<String> {
    all.behind(unit)
        .into_iter()
        .map(|one| one.option().to_string())
        .collect()
}

#[test]
fn a_unit_finds_the_option_that_defines_it() {
    let all = Definitions::from(vec![
        definition("service", "sshd", false),
        definition("service", "sshd", true),
        definition("timer", "backup", false),
        definition("mount", "/home/alice", false),
    ]);

    assert_eq!(
        options(&all, &unit("sshd.service")),
        ["systemd.services.sshd"]
    );
    assert_eq!(
        options(&all, &unit("backup.timer")),
        ["systemd.timers.backup"]
    );
    assert_eq!(
        options(&all, &unit("home-alice.mount")),
        ["fileSystems.\"/home/alice\""]
    );
    assert!(!all.contains(&unit("backup.service")));

    let of_user = UnitKey {
        manager: Manager::User,
        ..unit("sshd.service")
    };

    assert_eq!(options(&all, &of_user), ["systemd.user.services.sshd"]);
}

#[test]
fn an_instance_comes_before_its_template() {
    let template = definition("service", "getty@", false);
    let instance = definition("service", "getty@tty1", false);
    let all = Definitions::from(vec![template, instance]);

    assert_eq!(
        options(&all, &unit("getty@tty1.service")),
        ["systemd.services.\"getty@tty1\""]
    );
    assert_eq!(
        options(&all, &unit("getty@tty2.service")),
        ["systemd.services.\"getty@\""]
    );
    assert!(all.contains(&unit("getty@tty2.service")));
}

#[test]
fn a_modular_service_owns_the_units_that_start_with_its_name() {
    let all = Definitions::from(vec![definition("modular", "web", false)]);

    for name in ["web.service", "web-worker.service"] {
        assert_eq!(options(&all, &unit(name)), ["system.services.web"]);
        assert!(all.contains(&unit(name)));
    }

    assert!(!all.contains(&unit("webmail.service")));
}

#[test]
fn a_unit_of_a_home_is_named_below_its_user() {
    let mut service = definition("service", "agent", true);
    service.tree = OptionSource::HomeManager("alice".into());

    assert_eq!(
        service.option().as_str(),
        "home-manager.users.alice.systemd.user.services.agent"
    );
    assert_eq!(
        service.parent(),
        "home-manager.users.alice.systemd.user.services"
    );
}
