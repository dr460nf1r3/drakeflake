use super::*;

fn resolver(host: &str) -> Vec<IpAddr> {
    match host {
        "workstation" => vec!["192.0.2.50".parse().unwrap(), "127.0.0.2".parse().unwrap()],
        "beta.example" => vec!["192.0.2.12".parse().unwrap()],
        "me.example" => vec!["192.0.2.50".parse().unwrap()],
        "loop.example" => vec!["::1".parse().unwrap()],
        _ => Vec::new(),
    }
}

#[test]
fn a_target_that_is_this_machine_is_found() {
    let local = Some("workstation");
    let network = Network {
        resolve: &resolver,
        has_address: &|_| false,
    };

    for host in [
        "workstation",
        "WORKSTATION",
        "localhost",
        "127.0.0.1",
        "[::1]",
        "0.0.0.0",
        "192.0.2.50",
        "me.example",
        "loop.example",
    ] {
        assert!(is_local_target(host, local, &network), "{host}");
    }

    for host in ["192.0.2.11", "beta.example", "unknown.example"] {
        assert!(!is_local_target(host, local, &network), "{host}");
    }

    assert!(!is_local_target("192.0.2.50", None, &network));
}

/// NixOS gives the own name in `/etc/hosts` only a loopback address.
#[test]
fn an_address_of_an_interface_is_this_machine() {
    let own: IpAddr = "192.0.2.50".parse().unwrap();
    let network = Network {
        resolve: &|host| {
            if host == "workstation" {
                vec!["127.0.0.2".parse().unwrap()]
            } else {
                resolver(host)
            }
        },
        has_address: &|address| address == own,
    };

    for host in ["192.0.2.50", "me.example"] {
        assert!(
            is_local_target(host, Some("workstation"), &network),
            "{host}"
        );
    }

    assert!(!is_local_target(
        "beta.example",
        Some("workstation"),
        &network
    ));
}
