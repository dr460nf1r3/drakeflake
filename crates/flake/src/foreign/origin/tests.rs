use serde_json::json;

use super::*;

const STORE: &str = "/nix/store/00000000000000000000000000000000-source";

const LOCAL_HOSTS: &str = "localhost LOCALHOST. a.localhost %6cocalhost router nas.local nas.home.arpa \
    127.0.0.1 127.1 0x7f.0.0.0x1 2130706433 0.0.0.0 10.0.0.1 172.16.0.1 192.168.1.1 169.254.169.254 \
    100.100.100.100 [::1] [::] [::ffff:127.0.0.1] [fd00::1] [fe80::1] [fe80::1%25eth0] example.org@localhost";

fn check_from(reference: &str, node: &Value) -> Result<(), Misplaced> {
    let reference = reference.parse().unwrap();
    let home = Home {
        reference: &reference,
        store_path: Some(Path::new(STORE)),
    };

    home.check(
        &json!({"type": "github", "owner": "a", "repo": "b"}),
        &json!({"nodes": {"root": {"inputs": {"x": "x"}}, "x": node}, "root": "root", "version": 7_u8}),
    )
}

fn check(locked: &Value) -> Result<(), Misplaced> {
    check_from("github:a/b", &json!({"locked": locked}))
}

fn at(url: &str) -> Value {
    json!({"type": "tarball", "url": url})
}

#[test]
fn public_addresses_are_fine() {
    for locked in [
        json!({"type": "github", "owner": "NixOS", "repo": "nixpkgs"}),
        json!({"type": "gitlab", "owner": "a", "repo": "b", "host": "gitlab.gnome.org"}),
        json!({"type": "git", "url": "https://codeberg.org/a/b.git"}),
        json!({"type": "file", "url": "http://example.org:8080/a?b=/c@localhost"}),
        at("https://user@releases.nixos.org./a.tar.xz"),
        at("https://1.1.1.1/a.tar.gz"),
        at("https://[2606:4700:4700::1111]/a.tar.gz"),
    ] {
        assert_eq!(check(&locked), Ok(()), "{locked}");
    }
}

#[test]
fn files_of_this_machine_are_refused() {
    for locked in [
        json!({"type": "path", "path": "/home/me/secrets"}),
        json!({"type": "path", "path": "../secrets"}),
        json!({"type": "path", "path": format!("{STORE}/../other")}),
        json!({"type": "path", "path": format!("{STORE}-other")}),
        json!({"type": "git", "url": "file:///home/me/repo"}),
        json!({"type": "git", "url": "/home/me/repo"}),
        json!({"type": "hg", "url": "file:///home/me/repo"}),
        json!({"type": "git", "url": "ssh://git@github.com/me/private"}),
        at("file:///home/me/a.tar"),
        json!({"type": "indirect", "id": "nixpkgs"}),
        json!({"type": "something-new", "url": "https://example.org/a"}),
        json!({"type": "tarball"}),
        Value::Null,
    ] {
        assert!(check(&locked).is_err(), "{locked}");
    }
}

#[test]
fn addresses_of_the_local_network_are_refused() {
    for host in LOCAL_HOSTS.split_whitespace() {
        for address in [format!("http://{host}/a"), format!("https://{host}:80/a")] {
            assert!(check(&at(&address)).is_err(), "{address}");
        }
    }

    assert!(check(&at("http:///a")).is_err());

    for host in [json!("localhost"), json!(7_u8)] {
        let locked = json!({"type": "gitlab", "owner": "a", "repo": "b", "host": host});
        assert!(check(&locked).is_err(), "{locked}");
    }
}

#[test]
fn a_flake_of_a_local_server_may_use_that_server() {
    let node = json!({"locked": at("https://nas.lan/other.tar.gz")});

    assert_eq!(
        check_from("git+https://nas.lan:8443/me/flake", &node),
        Ok(())
    );
    assert!(check_from("git+https://nas2.lan/me/flake", &node).is_err());
}

#[test]
fn a_folder_of_the_flake_itself_is_fine() {
    let relative = json!({"parent": [], "locked": {"type": "path", "path": "./sub"}});
    assert_eq!(check_from("github:a/b", &relative), Ok(()));

    let written_by_lix = json!({"type": "path", "path": format!("{STORE}/sub")});
    assert_eq!(check(&written_by_lix), Ok(()));
}

#[test]
fn a_flake_that_was_moved_to_this_machine_is_refused() {
    let reference = "github:a/b".parse().unwrap();
    let home = Home {
        reference: &reference,
        store_path: None,
    };

    let locks = json!({"nodes": {"root": {}}, "root": "root", "version": 7_u8});

    assert!(
        home.check(&at("http://127.0.0.1/a.tar.gz"), &locks)
            .is_err()
    );
    assert!(
        home.check(&at("https://example.org/a.tar.gz"), &Value::Null)
            .is_err()
    );
}

#[test]
fn the_message_names_the_input_and_its_address() {
    let message = check(&json!({"type": "path", "path": "/home/me"}))
        .unwrap_err()
        .to_string();

    assert!(message.contains("\"x\" is /home/me."), "{message}");
}
