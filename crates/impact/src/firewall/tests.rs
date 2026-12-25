use super::*;
use crate::tests::write;

const UNIT: &str = "etc/systemd/system/firewall.service";
const START: &str = "x-firewall-start/bin/firewall-start";

fn iptables_system(rules: &str) -> tempfile::TempDir {
    let system = tempfile::tempdir().unwrap();
    write(
        system.path(),
        &[
            (
                UNIT,
                "[Service]\nExecStart=@/x-firewall-start/bin/firewall-start x\n",
            ),
            (START, rules),
        ],
    );
    system
}

fn shown(ports: &[Port]) -> Vec<String> {
    ports.iter().map(ToString::to_string).collect()
}

#[test]
fn only_the_ports_that_differ_are_named() {
    let before = iptables_system(
        "ip46tables -A nixos-fw -p tcp --dport 22 -j nixos-fw-accept \n\
         ip46tables -A nixos-fw -p tcp --dport 80 -j nixos-fw-accept \n",
    );

    let after = iptables_system(
        "ip46tables -A nixos-fw -p tcp --dport 22 -j nixos-fw-accept \n\
         ip46tables -A nixos-fw -p udp --dport 4000:4010 -j nixos-fw-accept -i wg0\n\
         iptables -t mangle -A nixos-fw-rpfilter -p udp --sport 67 --dport 68 -j RETURN\n",
    );

    let Some(FirewallChange::Ports { opened, closed }) = change(before.path(), after.path()) else {
        panic!("the ports are the same");
    };

    assert_eq!(shown(&opened), ["4000-4010/udp on wg0"]);
    assert_eq!(shown(&closed), ["80/tcp"]);
    assert_eq!(change(before.path(), before.path()), None);
}

#[test]
fn a_system_without_a_firewall_has_it_turned_off() {
    let on = iptables_system("ip46tables -N nixos-fw\n");
    let off = tempfile::tempdir().unwrap();

    assert_eq!(
        change(on.path(), off.path()),
        Some(FirewallChange::TurnedOff)
    );
    assert_eq!(
        change(off.path(), on.path()),
        Some(FirewallChange::TurnedOn)
    );
    assert_eq!(change(off.path(), off.path()), None);
}

#[test]
fn nftables_without_the_table_of_nixos_is_no_firewall() {
    let system = |rules: &str| {
        let system = tempfile::tempdir().unwrap();
        write(
            system.path(),
            &[
                (
                    "etc/systemd/system/nftables.service",
                    "[Service]\nExecStart=/nft -f @/x-nftables-rules\n",
                ),
                ("x-nftables-rules", rules),
            ],
        );
        system
    };

    let on = system("table inet nixos-fw {\n  chain input-allow {\n    tcp dport { 22 } accept\n");
    let off = system("table inet mine {\n}\n");

    assert_eq!(
        change(on.path(), off.path()),
        Some(FirewallChange::TurnedOff)
    );
    assert_eq!(change(off.path(), off.path()), None);
}

#[test]
fn nftables_lists_all_ports_of_an_interface_in_one_rule() {
    let rules = "
        iifname { \"lo\" } accept comment \"trusted interfaces\"
         tcp dport { 22, 8000-8010 } accept
        iifname eth0 udp dport { 53 } accept
        meta l4proto . th dport @temp-ports accept
        ip6 daddr fe80::/64 udp dport 546 accept comment \"DHCPv6 client\"
    ";

    assert_eq!(
        shown(&nftables(rules)),
        ["22/tcp", "8000-8010/tcp", "53/udp on eth0"]
    );
}
