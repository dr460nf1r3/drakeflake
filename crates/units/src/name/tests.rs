use super::*;

fn unit(name: &str) -> UnitName {
    name.parse().unwrap()
}

#[test]
fn unit_name_takes_systemd_names() {
    for good in [
        "sshd.service",
        "getty@tty1.service",
        "dev-disk-by\\x2dlabel-nixos.device",
        "nix-gc.timer",
    ] {
        assert_eq!(good.parse::<UnitName>().unwrap().as_str(), good);
    }
}

#[test]
fn unit_name_refuses_options_and_unknown_suffixes() {
    for bad in [
        "",
        ".service",
        "-f.service",
        "sshd",
        "sshd.conf",
        "a b.service",
        "a;id.service",
        "a/b.service",
    ] {
        assert_eq!(bad.parse::<UnitName>(), Err(NotAUnit), "{bad}");
    }
}

#[test]
fn a_mount_is_named_as_systemd_escapes_its_path() {
    for (path, name) in [
        ("/", "-.mount"),
        ("/home/alice/", "home-alice.mount"),
        ("/mnt/my-disk", r"mnt-my\x2ddisk.mount"),
        ("/.snapshots", r"\x2esnapshots.mount"),
        ("/srv/a b", r"srv-a\x20b.mount"),
    ] {
        assert_eq!(UnitName::of_mount(path).as_str(), name);
    }
}

#[test]
fn an_instance_knows_its_template() {
    let getty = unit("getty@tty1.service");

    assert_eq!(getty.template(), Some(unit("getty@.service")));
    assert!(!getty.is_template());
    assert!(unit("getty@.service").is_template());
    assert_eq!(unit("getty@.service").template(), None);
    assert_eq!(unit("nix-gc.timer").parts(), ("nix-gc", "timer"));
}

#[test]
fn a_unit_that_holds_the_session_is_disruptive() {
    assert!(unit("greetd.service").is_disruptive());
    assert!(!unit("nginx.service").is_disruptive());
}
