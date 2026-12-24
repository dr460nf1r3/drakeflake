use super::UnitChanges;
use crate::checks::UnitName;

fn read(lines: &[&str]) -> UnitChanges {
    UnitChanges::from_lines(lines.iter().copied())
}

fn names<'a>(units: impl IntoIterator<Item = &'a UnitName>) -> Vec<&'a str> {
    units.into_iter().map(UnitName::as_str).collect()
}

#[test]
fn each_list_of_a_dry_activation_lands_in_its_own_field() {
    let found = read(&[
        "would stop the following units: old.service, web.socket",
        "would NOT stop the following changed units: getty@tty1.service",
        "would activate the configuration...",
        "would reload the following units: dbus.service",
        "would restart the following units: nginx.service",
        "would start the following units: new.service",
    ]);

    assert_eq!(names(&found.stop), ["old.service", "web.socket"]);
    assert_eq!(names(&found.kept), ["getty@tty1.service"]);
    assert_eq!(names(&found.reload), ["dbus.service"]);
    assert_eq!(names(&found.restart), ["nginx.service"]);
    assert_eq!(names(&found.start), ["new.service"]);
}

#[test]
fn a_service_that_stops_and_comes_back_counts_as_a_restart() {
    let found = read(&[
        "would stop the following units: docker.service, docker.socket, gone.service, web.service",
        "would restart the following units: zed.service",
        "would start the following units: docker.socket, new.service, web.service",
    ]);

    assert_eq!(names(&found.stop), ["gone.service"]);
    assert_eq!(
        names(&found.restart),
        [
            "docker.service",
            "docker.socket",
            "web.service",
            "zed.service"
        ]
    );
    assert_eq!(names(&found.start), ["new.service"]);
}

#[test]
fn a_name_that_is_no_unit_is_left_out() {
    let found = read(&["would restart the following units: nginx.service, $(reboot), x"]);

    assert_eq!(names(&found.restart), ["nginx.service"]);
}

#[test]
fn stopped_and_restarted_containers_are_named_without_the_unit_parts() {
    let found = read(&[
        "would stop the following units: container@web.service",
        "would restart the following units: container@db.service, nginx.service",
        "would start the following units: container@new.service",
    ]);

    assert_eq!(found.containers().collect::<Vec<_>>(), ["db", "web"]);
}

#[test]
fn units_that_carry_the_connection_are_found_among_the_interrupted_ones() {
    let found = read(&[
        "would stop the following units: firewall.service",
        "would restart the following units: nginx.service, sshd.service, wg-quick-wg0.service",
        "would reload the following units: tailscaled.service",
    ]);

    assert_eq!(
        names(found.connection()),
        ["sshd.service", "wg-quick-wg0.service", "firewall.service"]
    );
}
